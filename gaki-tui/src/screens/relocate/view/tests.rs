use super::*;
use crate::screens::test_support::{draw as draw_on, row};

#[test]
fn label_value_and_status() {
    let vm = Props {
        title: "Move".into(),
        label: "Folder:".into(),
        value: "/mnt".into(),
        status: "Moving".into(),
    };
    let buf = draw_on(20, 6, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Move"));
    assert!(row(&buf, 1).starts_with("│Folder:"));
    assert!(row(&buf, 2).starts_with("│/mnt_"));
    assert!(row(&buf, 4).starts_with("│Moving"));
}
