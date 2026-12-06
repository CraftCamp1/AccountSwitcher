//! Finding and closing the Riot Client's and Riot games' processes.
//!
//! Each process is opened once, when it is found, and the handle is kept until it has been
//! checked, waited for and, if need be, ended. A handle pins the process object, so a process that
//! exits in the meantime can never be confused with a new one that reuses its PID.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use windows::core::PWSTR;
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, TerminateProcess, WaitForSingleObject, PROCESS_ACCESS_RIGHTS,
    PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible, PostMessageW, WM_CLOSE,
};

/// A running process, held open.
pub struct Process {
    pub pid: u32,
    /// The executable's file name.
    pub name: String,
    /// The executable's full path, when Windows lets us read it.
    pub image: Option<PathBuf>,
    handle: Option<HANDLE>,
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Some(h) = self.handle.take() {
            unsafe {
                let _ = CloseHandle(h);
            }
        }
    }
}

impl Process {
    /// Named one of `names` (ignoring case).
    pub fn is(&self, names: &[&str]) -> bool {
        names.iter().any(|n| n.eq_ignore_ascii_case(&self.name))
    }

    /// Its executable lies inside `dir`.
    pub fn inside(&self, dir: &Path) -> bool {
        let Some(image) = &self.image else { return false };
        let p = image.to_string_lossy().to_lowercase();
        let d = dir.to_string_lossy().to_lowercase();
        let d = d.trim_end_matches('\\');
        p.starts_with(d) && p[d.len()..].starts_with('\\')
    }

    /// Waits up to `timeout` for it to exit. True once it has.
    fn wait(&self, timeout: Duration) -> bool {
        let Some(h) = self.handle else { return false };
        unsafe { WaitForSingleObject(h, timeout.as_millis().min(u32::MAX as u128) as u32) == WAIT_OBJECT_0 }
    }

    fn terminate(&self) {
        if let Some(h) = self.handle {
            unsafe {
                let _ = TerminateProcess(h, 1);
            }
        }
    }
}

fn open_query(pid: u32) -> Option<HANDLE> {
    unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok() }
}

fn open(pid: u32) -> Option<HANDLE> {
    let full = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | PROCESS_TERMINATE;
    let watch = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
    let try_open = |access: PROCESS_ACCESS_RIGHTS| unsafe { OpenProcess(access, false, pid).ok() };
    try_open(full).or_else(|| try_open(watch))
}

fn image_buf(h: HANDLE, buf: &mut [u16; 1024]) -> Option<&[u16]> {
    let mut len = buf.len() as u32;
    unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len) }.ok()?;
    Some(&buf[..len as usize])
}

/// Case-insensitive UTF-16 prefix check: true when `path` lies directly or nested inside `dir_lower`
/// (which must be lowercased with no trailing backslash). Zero heap allocations for ASCII paths.
pub fn wide_inside(path: &[u16], dir_lower: &[u16]) -> bool {
    if path.len() <= dir_lower.len() || path[dir_lower.len()] != b'\\' as u16 {
        return false;
    }
    if path[..dir_lower.len()].iter().all(|&c| c < 128) {
        return path[..dir_lower.len()].iter().zip(dir_lower).all(|(&a, &b)| {
            let la = if (b'A' as u16..=b'Z' as u16).contains(&a) { a + 32 } else { a };
            la == b
        });
    }
    let p_lower: Vec<u16> = String::from_utf16_lossy(&path[..dir_lower.len()]).to_lowercase().encode_utf16().collect();
    p_lower == dir_lower
}

/// Pre-normalizes a directory path for allocation-free `wide_inside` checks.
pub fn normalize_dir(dir: &Path) -> Vec<u16> {
    dir.to_string_lossy().trim_end_matches('\\').to_lowercase().encode_utf16().collect()
}

/// Every running process whose executable name `wanted` accepts, opened, in one pass over one
/// snapshot. PID 0 (System Idle) and 4 (System) are never included.
pub fn scan(wanted: impl Fn(&str) -> bool) -> Vec<Process> {
    scan_with(wanted, |_, _| true)
}

/// Like `scan`, but filters with `keep(name, image_utf16)` using only
/// `PROCESS_QUERY_LIMITED_INFORMATION` before upgrading matching processes to a terminable handle.
/// Holding the query handle open during upgrade prevents PID reuse between check and open.
pub fn scan_with(
    name_wanted: impl Fn(&str) -> bool,
    mut keep: impl FnMut(&str, Option<&[u16]>) -> bool,
) -> Vec<Process> {
    let mut out = Vec::new();
    let mut buf = [0u16; 1024];
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut ok = Process32FirstW(snap, &mut e).is_ok();
        while ok {
            if e.th32ProcessID > 4 {
                let end = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
                let name = String::from_utf16_lossy(&e.szExeFile[..end]);
                if name_wanted(&name) {
                    let q = open_query(e.th32ProcessID);
                    let img = q.and_then(|h| image_buf(h, &mut buf));
                    if keep(&name, img) {
                        let image = img.map(|s| PathBuf::from(String::from_utf16_lossy(s)));
                        let handle = open(e.th32ProcessID);
                        out.push(Process { pid: e.th32ProcessID, name, image, handle });
                    }
                    if let Some(h) = q {
                        let _ = CloseHandle(h);
                    }
                }
            }
            ok = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// Processes named one of `names` and inside `dir`.
pub fn find(names: &[&str], dir: &Path) -> Vec<Process> {
    let dir_w = normalize_dir(dir);
    scan_with(|n| names.iter().any(|x| x.eq_ignore_ascii_case(n)), |_, img| img.is_some_and(|p| wide_inside(p, &dir_w)))
}

/// Visible top-level windows owned by processes named one of `names` inside `dir`.
/// Enumerates visible windows first (~15–40) instead of snapshotting every OS process (~300+).
pub fn windows_of_exes(names: &[&str], dir: &Path) -> Vec<HWND> {
    struct Ctx<'a> {
        names: &'a [&'a str],
        dir_w: Vec<u16>,
        checked: Vec<(u32, bool)>,
        buf: [u16; 1024],
        out: Vec<HWND>,
    }
    impl Ctx<'_> {
        fn matches_pid(&mut self, pid: u32) -> bool {
            if pid <= 4 {
                return false;
            }
            if let Some(&(_, hit)) = self.checked.iter().find(|&&(p, _)| p == pid) {
                return hit;
            }
            let hit = (|| {
                let h = open_query(pid)?;
                let ok = image_buf(h, &mut self.buf).is_some_and(|p| {
                    if !wide_inside(p, &self.dir_w) {
                        return false;
                    }
                    let tail = &p[self.dir_w.len() + 1..];
                    let fname = tail.rsplit(|&c| c == b'\\' as u16).next().unwrap_or(tail);
                    let fname_s = String::from_utf16_lossy(fname);
                    self.names.iter().any(|n| n.eq_ignore_ascii_case(&fname_s))
                });
                unsafe {
                    let _ = CloseHandle(h);
                }
                Some(ok)
            })()
            .unwrap_or(false);
            self.checked.push((pid, hit));
            hit
        }
    }
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> windows::core::BOOL {
        if !unsafe { IsWindowVisible(h) }.as_bool() {
            return true.into();
        }
        let ctx = unsafe { &mut *(l.0 as *mut Ctx) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if ctx.matches_pid(pid) {
            ctx.out.push(h);
        }
        true.into()
    }
    let mut ctx = Ctx { names, dir_w: normalize_dir(dir), checked: Vec::new(), buf: [0u16; 1024], out: Vec::new() };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    ctx.out
}

/// Visible top-level windows owned by these processes.
pub fn windows_of(procs: &[Process]) -> Vec<HWND> {
    struct Ctx {
        pids: Vec<u32>,
        out: Vec<HWND>,
    }
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> windows::core::BOOL {
        let ctx = unsafe { &mut *(l.0 as *mut Ctx) };
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, Some(&mut pid)) };
        if ctx.pids.contains(&pid) && unsafe { IsWindowVisible(h) }.as_bool() {
            ctx.out.push(h);
        }
        true.into()
    }
    let mut ctx = Ctx { pids: procs.iter().map(|p| p.pid).collect(), out: Vec::new() };
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut ctx as *mut Ctx as isize));
    }
    ctx.out
}

/// Waits until every process has exited, up to `timeout` in all. True when they all did.
fn wait_all(procs: &[Process], timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    procs.iter().all(|p| p.wait(deadline.saturating_duration_since(Instant::now())))
}

/// Asks each process's windows to close (like clicking X), waits up to `grace`, then ends
/// whatever is still running. True when every process is gone afterwards.
pub fn close(procs: &[Process], grace: Duration) -> bool {
    if procs.is_empty() {
        return true;
    }
    if !grace.is_zero() {
        for h in windows_of(procs) {
            unsafe {
                let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        if wait_all(procs, grace) {
            return true;
        }
    }
    for p in procs {
        if !p.wait(Duration::ZERO) {
            p.terminate();
        }
    }
    wait_all(procs, Duration::from_secs(10))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_inside_handles_case_boundaries_and_unicode() {
        let dir = normalize_dir(Path::new(r"C:\Riot Games\VALORANT\"));
        let w = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
        assert!(wide_inside(&w(r"c:\riot games\valorant\live\VALORANT.exe"), &dir));
        assert!(wide_inside(&w(r"C:\RIOT GAMES\VALORANT\foo.exe"), &dir));
        assert!(!wide_inside(&w(r"C:\Riot Games\VALORANT2\foo.exe"), &dir));
        assert!(!wide_inside(&w(r"C:\Riot Games\VALORANT"), &dir));

        let udir = normalize_dir(Path::new(r"C:\Spiele\Übung"));
        assert!(wide_inside(&w(r"C:\Spiele\übung\game.exe"), &udir));
        assert!(!wide_inside(&w(r"C:\Spiele\übung2\game.exe"), &udir));
    }
}
