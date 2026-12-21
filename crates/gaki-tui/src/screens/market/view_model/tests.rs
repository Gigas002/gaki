use super::*;

fn listing(name: &str, price: u64, quantity: u64, kind: &str) -> MarketListing {
    MarketListing {
        name: name.into(),
        price,
        quantity,
        kind: kind.into(),
    }
}

#[test]
fn none_says_so() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.title, "Market listings (0)");
    assert_eq!(
        vm.lines,
        vec![vec![Seg::new("No active listings.", Tone::Plain)]]
    );
}

#[test]
fn a_row_has_price_quantity_over_one_and_kind() {
    let mut browser = Browser::new(vec![]);
    browser.market = vec![
        listing("Card", 199, 1, "listing"),
        listing("Gem", 25, 4, "buy order"),
    ];
    let vm = build(&browser);
    let text = |l: &Vec<Seg>| l.iter().map(|s| s.text.as_str()).collect::<String>();
    assert_eq!(
        text(&vm.lines[0]),
        format!("Card  {}  [listing]", browser.market[0].price_text())
    );
    assert_eq!(vm.lines[1][2], Seg::new(" x4", Tone::Dim));
}

#[test]
fn rows_start_at_the_scroll_position() {
    let mut browser = Browser::new(vec![]);
    browser.market = vec![listing("A", 1, 1, "listing"), listing("B", 1, 1, "listing")];
    browser.market_scroll = 1;
    let vm = build(&browser);
    assert_eq!(vm.lines.len(), 1);
    assert_eq!(vm.lines[0][0].text, "B");
}
