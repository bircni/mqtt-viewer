//! A small log that outlives a crash.
//!
//! Release builds on Windows have no console, so a panic message or an out-of-memory abort vanishes with the
//! process. The session log records when the app starts, a status line every few minutes, any panic and a clean
//! exit. A session without an exit line (or with a panic) ended unexpectedly, which the next start reports. An
//! allocation failure aborts without running any code, so for that case the last status lines are the evidence:
//! they show whether the topics and the stored bytes kept growing.

use std::fs::OpenOptions;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use jiff::Timestamp;

/// The log is moved to `<name>.old` at start once it is larger than this.
pub const MAX_LOG_BYTES: u64 = 256 * 1024;

const START: &str = "start";
const EXIT: &str = "exit";
const PANIC: &str = "panic";

/// The log of the running session. Dropping it records a clean exit.
#[derive(Debug)]
pub struct SessionLog {
    path: PathBuf,
}

impl SessionLog {
    /// Starts a session in the log at `path`. Also returns whether the previous session ended unexpectedly.
    #[must_use]
    pub fn start(path: PathBuf) -> (Self, bool) {
        let previous = std::fs::read_to_string(&path).unwrap_or_default();
        let unclean = ended_unexpectedly(&previous);
        if std::fs::metadata(&path).is_ok_and(|metadata| metadata.len() > MAX_LOG_BYTES) {
            let mut old = path.clone().into_os_string();
            old.push(".old");
            let _ = std::fs::rename(&path, old);
        }
        let log = Self { path };
        log.write(&format!("{START} v{}", env!("CARGO_PKG_VERSION")));
        (log, unclean)
    }

    /// Where the log is written.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Appends a status line.
    pub fn status(&self, text: &str) {
        self.write(&format!("status {text}"));
    }

    /// Records panics in this log, in addition to whatever the current panic hook does.
    pub fn record_panics(&self) {
        let path = self.path.clone();
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let thread = std::thread::current();
            append(&path, &panic_line(thread.name().unwrap_or("unnamed"), &info.to_string()));
            previous(info);
        }));
    }

    fn write(&self, line: &str) {
        append(&self.path, line);
    }
}

impl Drop for SessionLog {
    fn drop(&mut self) {
        self.write(EXIT);
    }
}

/// The line recorded for a panic on `thread` with `message` (which includes the location).
#[must_use]
pub fn panic_line(thread: &str, message: &str) -> String {
    // One line per entry keeps the log easy to scan; the message may span several.
    format!("{PANIC} in thread '{thread}': {}", message.replace('\n', " | "))
}

/// Whether the last session in `log` ended without an exit line or with a panic.
#[must_use]
pub fn ended_unexpectedly(log: &str) -> bool {
    let events: Vec<&str> = log.lines().filter_map(event).collect();
    let Some(start) = events.iter().rposition(|event| *event == START) else { return false };
    let session = &events[start..];
    session.contains(&PANIC) || session.last() != Some(&EXIT)
}

/// The event word of a log line, after the timestamp.
fn event(line: &str) -> Option<&str> {
    line.split_whitespace().nth(1)
}

/// Appends `line` with a timestamp. Failures are ignored: the log must never take the app down with it.
fn append(path: &Path, line: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{} {line}", Timestamp::now());
    }
}
