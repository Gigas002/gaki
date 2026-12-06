use super::*;

/// A downgrade thread that panicked while holding the status left the lock poisoned,
/// and the next draw panicked on its `unwrap`. The status reads as none instead.
#[test]
fn a_poisoned_downgrade_status_reads_as_none() {
    let browser = Browser::new(vec![]);
    let busy = Arc::clone(&browser.versions_busy);
    let _ = std::thread::spawn(move || {
        let _guard = busy.lock().unwrap();
        panic!("the downgrade thread panics");
    })
    .join();
    assert!(browser.versions_busy.is_poisoned());
    assert_eq!(browser.downgrade_busy_text(), None);
}
