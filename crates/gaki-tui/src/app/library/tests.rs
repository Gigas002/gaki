use super::*;

#[test]
fn the_art_waits_for_input_to_settle() {
    let key = Instant::now();
    assert!(!settled(key, key));
    assert!(!settled(key, key + Duration::from_millis(199)));
    assert!(settled(key, key + Duration::from_millis(200)));
}
