//! Everything that touches Windows: files, clock, hosts file and DNS.

use crate::logic::{self, State};
use std::path::PathBuf;
use std::process::Command;
use std::{env, fs, io};

/// Set at start-up on phones, where there is no APPDATA folder.
pub static MOBILE_DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

fn data_dir() -> PathBuf {
    let base = MOBILE_DIR.get().cloned().or_else(|| env::var_os("APPDATA").map(PathBuf::from)).unwrap_or_else(env::temp_dir);
    base.join("RiseUp")
}

/// Each account keeps its own progress file on this PC.
fn state_file(uid: &str) -> PathBuf {
    let safe: String = uid.chars().filter(char::is_ascii_alphanumeric).collect();
    data_dir().join(format!("state-{safe}.txt"))
}

pub fn load(uid: &str) -> State {
    let path = state_file(uid);
    // The first account to sign in takes over progress saved before accounts existed.
    let old = data_dir().join("state.txt");
    if !path.exists() && old.exists() {
        let _ = fs::rename(old, &path);
    }
    let mut state = fs::read_to_string(path).map(|t| State::from_text(&t)).unwrap_or_default();
    // Blocked sites protect the whole PC, so all accounts share one list.
    match fs::read_to_string(data_dir().join("sites.txt")) {
        Ok(list) => state.custom = list.lines().filter_map(logic::clean_domain).collect(),
        Err(_) => {}
    }
    state
}

pub fn save(uid: &str, state: &State) -> io::Result<()> {
    fs::create_dir_all(data_dir())?;
    fs::write(data_dir().join("sites.txt"), state.custom.join("\n"))?;
    fs::write(state_file(uid), state.to_text())
}

pub fn delete_account_data(uid: &str) {
    let _ = fs::remove_file(state_file(uid));
}

/// Saved as three lines: user id, email, refresh token. The password is never stored.
pub fn read_session() -> Option<(String, String, String)> {
    let text = fs::read_to_string(data_dir().join("session.txt")).ok()?;
    let mut lines = text.lines().map(str::to_string);
    Some((lines.next()?, lines.next()?, lines.next()?))
}

pub fn write_session(uid: &str, email: &str, token: &str) -> io::Result<()> {
    fs::create_dir_all(data_dir())?;
    fs::write(data_dir().join("session.txt"), format!("{uid}\n{email}\n{token}\n"))
}

pub fn clear_session() {
    let _ = fs::remove_file(data_dir().join("session.txt"));
}

#[cfg(windows)]
pub fn today() -> i64 {
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime { year: u16, month: u16, dow: u16, day: u16, h: u16, m: u16, s: u16, ms: u16 }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetLocalTime(t: *mut SystemTime);
    }
    let mut t = SystemTime::default();
    // SAFETY: GetLocalTime only fills the struct we pass in.
    unsafe { GetLocalTime(&mut t) };
    logic::day_number(t.year as i64, t.month as i64, t.day as i64)
}

#[cfg(not(windows))]
pub fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    (secs / 86_400) as i64
}

fn hosts_path() -> PathBuf {
    // RISEUP_HOSTS lets you try the blocker on a copy of the file.
    if let Some(p) = env::var_os("RISEUP_HOSTS") {
        return PathBuf::from(p);
    }
    let root = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    PathBuf::from(root).join(r"System32\drivers\etc\hosts")
}

// Read and write byte for byte, so non-English comments in the file survive.
fn read_hosts() -> io::Result<String> {
    Ok(fs::read(hosts_path())?.into_iter().map(char::from).collect())
}

fn write_hosts(text: &str) -> io::Result<()> {
    let bytes: Vec<u8> = text.chars().map(|c| c as u8).collect();
    fs::write(hosts_path(), bytes)
}

pub fn is_blocked() -> bool {
    read_hosts().map(|h| logic::is_blocked(&h)).unwrap_or(false)
}

fn powershell(script: &str) -> Result<(), String> {
    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no console window
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

/// Runs inside the administrator copy of the app.
pub fn apply(block: bool, custom: &[String]) -> Result<(), String> {
    let old = read_hosts().map_err(|e| format!("Cannot read hosts file: {e}"))?;
    let backup = hosts_path().with_extension("riseup-backup");
    if !backup.exists() {
        fs::copy(hosts_path(), &backup).map_err(|e| format!("Backup failed: {e}"))?;
    }
    let new = if block { logic::add_block(&old, custom) } else { logic::remove_block(&old) };
    write_hosts(&new).map_err(|e| format!("Cannot write hosts file: {e}"))?;

    // Leave DNS alone during a practice run on a copy.
    if env::var_os("RISEUP_HOSTS").is_some() {
        return Ok(());
    }
    // Cloudflare for Families: filters malware and adult content.
    let dns = if block {
        "-ServerAddresses ('1.1.1.3','1.0.0.3','2606:4700:4700::1113','2606:4700:4700::1003')"
    } else {
        "-ResetServerAddresses"
    };
    powershell(&format!(
        "$ErrorActionPreference='Stop'; \
         Get-NetAdapter -Physical | Where-Object Status -eq 'Up' | \
         ForEach-Object {{ Set-DnsClientServerAddress -InterfaceIndex $_.ifIndex {dns} }}; \
         Clear-DnsClientCache"
    ))
}

/// Starts this same program as administrator (Windows shows its UAC prompt).
pub fn run_elevated(block: bool, custom: &[String]) -> Result<(), String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let exe = exe.display().to_string().replace('\'', "''");
    let flag = if block { "--block" } else { "--unblock" };
    // Domains are validated by clean_domain, so they are safe inside quotes.
    let list: Vec<String> = custom.iter().filter_map(|d| logic::clean_domain(d)).collect();
    let args = if list.is_empty() {
        format!("'{flag}'")
    } else {
        format!("'{flag}','{}'", list.join(","))
    };
    powershell(&format!(
        "$ErrorActionPreference='Stop'; \
         $p = Start-Process -FilePath '{exe}' -ArgumentList {args} -Verb RunAs -Wait -PassThru; \
         exit $p.ExitCode"
    ))
    .map_err(|_| "Nothing changed, or only part did. Accept the administrator prompt and try again.".into())
}
