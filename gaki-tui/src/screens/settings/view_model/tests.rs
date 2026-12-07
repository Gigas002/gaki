use super::*;

#[test]
fn every_key_has_a_row_and_the_selected_one_is_marked() {
    let view = SettingsView::default();
    let vm = build(&view);
    let Body::Settings { rows, selected, .. } = &vm.body else {
        panic!("the Settings tab");
    };
    assert_eq!(rows.len(), SPECS.len());
    assert_eq!(*selected, 0);
    assert_eq!(rows[0][0].tone, Tone::Selection);
    assert_eq!(rows[1][0].tone, Tone::Label);
    assert_eq!(rows[0][1].text, format!("{:<30}", SPECS[0].label));
}

#[test]
fn the_tab_bar_selects_the_shown_tab_and_names_the_switch_key() {
    let segs = tab_bar(Tab::Check);
    let selected: Vec<&str> = segs
        .iter()
        .filter(|s| s.tone == Tone::Selection)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(selected, [format!(" {} ", Tab::Check.label())]);
    assert!(segs.last().is_some_and(|s| s.text.contains("switch")));
}

#[test]
fn check_says_what_it_found() {
    assert_eq!(check_lines(None), vec![dim("Checking…")]);
}

#[test]
fn how_names_the_edit() {
    assert_eq!(how(Edit::Prompt), "Enter edits it");
    assert_eq!(how(Edit::Profile), "Enter picks the next value");
}
