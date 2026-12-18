use ingle_core::crash::{CrashLog, Verdict, WINDOW_MS};

#[test]
fn reloads_three_times_then_stops() {
    let mut log = CrashLog::default();
    assert_eq!(log.record(0), Verdict::Reload);
    assert_eq!(log.record(10), Verdict::Reload);
    assert_eq!(log.record(20), Verdict::Reload);
    assert_eq!(log.record(30), Verdict::Stop);
}

#[test]
fn old_crashes_are_forgotten() {
    let mut log = CrashLog::default();
    for t in [0, 10, 20] {
        log.record(t);
    }
    assert_eq!(log.record(WINDOW_MS + 15), Verdict::Reload);
}

#[test]
fn clear_starts_over() {
    let mut log = CrashLog::default();
    for t in [0, 1, 2, 3] {
        log.record(t);
    }
    log.clear();
    assert_eq!(log.record(4), Verdict::Reload);
}
