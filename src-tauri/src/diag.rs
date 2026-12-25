// Startup timing log for the Korean test build.
// Writes %APPDATA%\trguing-diag.log. No credentials or torrent names are logged.

use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Mutex, OnceLock,
    },
    time::{Instant, SystemTime, UNIX_EPOCH},
};

const MAX_LOG_SIZE: u64 = 1024 * 1024;
const VERBOSE_REQUESTS: usize = 60;
const SLOW_MS: u128 = 1000;

static START: OnceLock<Instant> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());
static REQUESTS: AtomicUsize = AtomicUsize::new(0);

fn log_path() -> Option<PathBuf> {
    std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join("trguing-diag.log"))
}

pub fn init() {
    let _ = START.set(Instant::now());
    if let Some(path) = log_path() {
        if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG_SIZE) {
            let _ = std::fs::rename(&path, path.with_extension("log.1"));
        }
    }
    log(&format!("=== process start pid {}", std::process::id()));
}

pub fn log(message: &str) {
    let Some(path) = log_path() else { return };
    let since_start = START.get().map(|s| s.elapsed().as_millis()).unwrap_or(0);
    let epoch_ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let _guard = LOCK.lock();
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{epoch_ms} +{since_start}ms {message}");
    }
}

/// Logs the first requests after start, then only slow or failed ones.
pub fn log_request(message: &str, elapsed_ms: u128, failed: bool) {
    let count = REQUESTS.fetch_add(1, Ordering::Relaxed);
    if count < VERBOSE_REQUESTS || failed || elapsed_ms > SLOW_MS {
        log(message);
    }
}

#[tauri::command]
pub async fn diag_log(line: String) {
    log(&line);
}
