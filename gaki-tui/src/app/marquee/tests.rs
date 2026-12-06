use super::*;

#[test]
fn advances_one_step_per_interval() {
    let mut marquee = Marquee::new(Instant::now());
    assert_eq!(marquee.tick_at(Some(0), Duration::ZERO), 0);
    assert_eq!(marquee.tick_at(Some(0), Duration::from_millis(1000)), 4);
}

#[test]
fn restarts_when_the_highlight_moves() {
    let mut marquee = Marquee::new(Instant::now());
    marquee.tick_at(Some(0), Duration::ZERO);
    assert_eq!(marquee.tick_at(Some(1), Duration::from_millis(1000)), 0);
    assert_eq!(marquee.tick_at(Some(1), Duration::from_millis(1500)), 2);
}

#[test]
fn the_step_follows_the_time_it_is_given() {
    let start = Instant::now();
    let mut marquee = Marquee::new(start);
    assert_eq!(marquee.tick(Some(0), start), 0);
    assert_eq!(marquee.tick(Some(0), start + Duration::from_millis(749)), 2);
    assert_eq!(marquee.tick(Some(0), start + Duration::from_millis(750)), 3);
}
