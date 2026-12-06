use super::*;
use crate::screens::test_support::{draw as draw_on, row};

#[test]
fn the_question_is_drawn() {
    let buf = draw_on(30, 5, |f| draw(f, f.area(), "Uninstall X?"));
    assert!(row(&buf, 0).starts_with("╭Confirm"));
    assert!(row(&buf, 1).contains("Uninstall X?"));
}
