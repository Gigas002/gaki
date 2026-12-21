use super::*;

#[test]
fn a_centred_area_is_the_given_share() {
    let area = Rect::new(0, 0, 100, 50);
    // The odd row of the margin goes above.
    assert_eq!(centered_rect(60, 50, area), Rect::new(20, 13, 60, 25));
}
