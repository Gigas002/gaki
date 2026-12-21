use super::*;

#[test]
fn the_rows_pair_the_entries() {
    let vm = build(3);
    assert_eq!(vm.scroll, 3);
    assert_eq!(row_count() as usize, vm.entries.len().div_ceil(2));
    assert_eq!(vm.entries[0], Entry::Header("Navigation"));
    assert!(vm.title.starts_with("Help \u{2014} "));
    assert!(vm.title.ends_with(" close"));
}

#[test]
fn the_steam_rules_come_last() {
    let entries = entries();
    assert_eq!(
        entries.last(),
        Some(&Entry::Binding("details", "docs/STEAM-RULES.md"))
    );
    assert!(entries.contains(&Entry::Header("Steam rules")));
}
