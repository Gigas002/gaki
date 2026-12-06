use super::*;
use crate::app::steam::Depot;

fn depot(id: u64, name: &str) -> Depot {
    Depot {
        id,
        name: name.into(),
        size: 1024,
        ..Default::default()
    }
}

#[test]
fn a_depot_is_named_once() {
    let view = DepotsView {
        list: Load::Ready(vec![depot(1, ""), depot(2, "Depot 2"), depot(3, "Content")]),
        ..DepotsView::default()
    };
    let vm = build(&view);
    assert_eq!(vm.title, "Depots (3)");
    let labels: Vec<&str> = vm
        .rows
        .iter()
        .map(|r| r.lines[0][1].text.as_str())
        .collect();
    assert_eq!(labels, ["1", "Depot 2", "Content (3)"]);
    assert_eq!(vm.rows[0].lines[0][1].tone, Tone::Selection);
    assert_eq!(vm.selected, Some(0));
}

#[test]
fn loading_failing_and_empty_say_so() {
    let mut view = DepotsView {
        list: Load::Failed("down".into()),
        ..DepotsView::default()
    };
    assert_eq!(
        build(&view).rows,
        vec![Item::from(dim("Couldn't load depots: down"))]
    );
    view.list = Load::Ready(vec![]);
    let vm = build(&view);
    assert_eq!((vm.title.as_str(), vm.selected), ("Depots (0)", None));
    assert_eq!(vm.rows, vec![Item::from(dim("No depots."))]);
}

#[test]
fn the_keys_name_files_only_with_the_feature() {
    let vm = build(&DepotsView::default());
    let keys = &vm.footer[0][0].text;
    assert_eq!(keys.contains("files"), cfg!(feature = "depot"));
    assert!(keys.contains("SteamDB"));
}
