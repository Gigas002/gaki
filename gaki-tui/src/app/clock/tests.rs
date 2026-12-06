use super::*;

#[test]
fn a_manual_clock_moves_only_when_told() {
    let start = Instant::now();
    let clock = ManualClock::new(start);
    assert_eq!(clock.now(), start);
    clock.advance(Duration::from_millis(250));
    assert_eq!(clock.now(), start + Duration::from_millis(250));
}

#[test]
fn the_system_clock_never_goes_back() {
    let a = SystemClock.now();
    assert!(SystemClock.now() >= a);
}
