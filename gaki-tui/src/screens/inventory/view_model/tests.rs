use super::*;

fn item(name: &str, amount: u64, item_type: &str) -> InventoryItem {
    InventoryItem {
        name: name.into(),
        amount,
        item_type: item_type.into(),
        ..Default::default()
    }
}

#[test]
fn none_says_so() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.title, "Inventory (0)");
    assert_eq!(
        vm.lines,
        vec![vec![Seg::new("No inventory items.", Tone::Plain)]]
    );
}

#[test]
fn a_stack_shows_its_count_and_type_only_when_there_are_some() {
    let mut browser = Browser::new(vec![]);
    browser.inventory = vec![item("Card", 3, "Trading Card"), item("Gem", 1, "")];
    let vm = build(&browser);
    assert_eq!(vm.title, "Inventory (2)");
    assert_eq!(
        vm.lines[0],
        vec![
            Seg::new("Card", Tone::Value),
            Seg::new(" x3", Tone::Accent),
            Seg::new(" (Trading Card)", Tone::Dim)
        ]
    );
    assert_eq!(vm.lines[1], vec![Seg::new("Gem", Tone::Value)]);
}

#[test]
fn rows_start_at_the_scroll_position() {
    let mut browser = Browser::new(vec![]);
    browser.inventory = vec![item("A", 1, ""), item("B", 1, "")];
    browser.inv_scroll = 1;
    assert_eq!(
        build(&browser).lines,
        vec![vec![Seg::new("B", Tone::Value)]]
    );
}
