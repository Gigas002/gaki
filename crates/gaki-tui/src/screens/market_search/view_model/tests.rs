use super::*;

fn result(name: &str, listings: u64, app: &str) -> MarketSearchResult {
    MarketSearchResult {
        name: name.into(),
        sell_listings: listings,
        app_name: app.into(),
        ..Default::default()
    }
}

#[test]
fn before_a_search_it_says_how() {
    let vm = build(&Browser::new(vec![]), 10);
    assert_eq!(vm.lines[0][0], Seg::new("Search: ", Tone::Value));
    assert!(vm.lines[1].is_empty());
    assert_eq!(
        vm.lines[2][0].text,
        "Type a query and press [Enter] to search."
    );
    assert!(vm.title.starts_with("Market search ("));
}

#[test]
fn results_scroll_to_the_highlight_below_the_status() {
    let mut browser = Browser::new(vec![]);
    browser.market_search_status = "3 results".into();
    browser.market_results = vec![
        result("A", 0, ""),
        result("B", 2, "Game"),
        result("C", 0, ""),
    ];
    browser.market_results_index = 1;
    // Three header rows (query, status, blank) leave one for the results.
    let vm = build(&browser, 4);
    assert_eq!(vm.lines[1], vec![Seg::new("3 results", Tone::Status)]);
    assert_eq!(vm.lines.len(), 4);
    let b = &vm.lines[3];
    assert_eq!(
        b[1],
        Seg::new(browser.market_results[1].display_name(), Tone::Selection)
    );
    assert!(b.contains(&Seg::new("  x2", Tone::Dim)));
    assert!(b.contains(&Seg::new("  [Game]", Tone::Dim)));
}
