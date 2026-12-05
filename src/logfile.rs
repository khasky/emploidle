use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock, PoisonError};

const LIMIT: u64 = 5 * 1024 * 1024;
static PATH: OnceLock<PathBuf> = OnceLock::new();
static LOCK: Mutex<()> = Mutex::new(());

/// Sets the log file and records panics from every thread in it.
pub fn init(path: PathBuf) {
    let _ = PATH.set(path);
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        write(&format!(
            "Panic in thread {}: {info}\n{}",
            std::thread::current().name().unwrap_or("unnamed"),
            std::backtrace::Backtrace::force_capture()
        ));
        default(info);
    }));
}

/// Appends a timestamped line. Logging is best effort: a failure here must never stop activity.
pub fn write(message: &str) {
    let Some(path) = PATH.get() else {
        return;
    };
    let _lock = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    if fs::metadata(path).is_ok_and(|metadata| metadata.len() > LIMIT) {
        let _ = fs::rename(path, path.with_extension("log.old"));
    }
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(
            file,
            "{} {message}",
            chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
        );
    }
}
