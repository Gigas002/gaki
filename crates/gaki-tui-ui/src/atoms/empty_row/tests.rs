use super::*;

#[test]
fn an_empty_list_has_one_row() {
    assert_eq!(empty_list_rows(&Theme::default(), "No DLC.").len(), 1);
}
