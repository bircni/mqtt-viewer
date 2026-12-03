use crate::session_log::{MAX_LOG_BYTES, SessionLog, ended_unexpectedly, panic_line};

fn lines(path: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap().lines().map(|line| line.split_once(' ').unwrap().1.to_owned()).collect()
}

#[test]
fn a_clean_session_is_recorded_from_start_to_exit() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("logs").join("session.log");
    let (log, unclean) = SessionLog::start(path.clone());
    assert!(!unclean, "there was no previous session");
    log.status("topics=3");
    drop(log);
    assert_eq!(
        lines(&path),
        [format!("start v{}", env!("CARGO_PKG_VERSION")), "status topics=3".to_owned(), "exit".to_owned()]
    );
    assert!(!SessionLog::start(path).1);
}

#[test]
fn a_session_that_never_exited_is_reported_on_the_next_start() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.log");
    let (log, _) = SessionLog::start(path.clone());
    log.status("topics=4000000");
    // What an out-of-memory abort leaves behind: no exit line.
    std::mem::forget(log);
    let (log, unclean) = SessionLog::start(path.clone());
    assert!(unclean);
    drop(log);
    assert!(!SessionLog::start(path).1, "only the session right before counts");
}

#[test]
fn a_panic_marks_the_session_even_when_it_still_exits() {
    let log = "2026-12-03T01:00:00Z start v1\n\
               2026-12-03T02:00:00Z panic in thread 'main': panicked at src/x.rs:1:1: boom\n\
               2026-12-03T02:00:00Z exit\n";
    assert!(ended_unexpectedly(log));
    assert!(!ended_unexpectedly(&format!("{log}2026-12-03T03:00:00Z start v1\n2026-12-03T04:00:00Z exit\n")));
    assert!(!ended_unexpectedly(""));
}

#[test]
fn panic_messages_stay_on_one_line() {
    assert_eq!(
        panic_line("mqtt-connection", "panicked at src/worker.rs:10:5:\nindex out of bounds"),
        "panic in thread 'mqtt-connection': panicked at src/worker.rs:10:5: | index out of bounds"
    );
}

#[test]
fn a_large_log_is_moved_aside() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.log");
    let filler = "2026-12-03T01:00:00Z status x\n".repeat(usize::try_from(MAX_LOG_BYTES).unwrap() / 20);
    std::fs::write(&path, format!("2026-12-03T00:00:00Z start v1\n{filler}")).unwrap();
    let (log, unclean) = SessionLog::start(path.clone());
    assert!(unclean, "the report still looks at the old session");
    drop(log);
    assert_eq!(lines(&path).len(), 2);
    assert!(dir.path().join("session.log.old").metadata().unwrap().len() > MAX_LOG_BYTES);
}
