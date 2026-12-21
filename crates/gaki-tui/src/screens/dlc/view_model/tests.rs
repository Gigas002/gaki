use super::*;

fn dlc(owned: bool, installed: bool, disabled: bool) -> Dlc {
    Dlc {
        app_id: 7,
        name: Some("Pack".into()),
        owned: Some(owned),
        installed: Some(installed),
        disabled: Some(disabled),
    }
}

fn state(entry: Dlc) -> Seg {
    let mut browser = Browser::new(vec![]);
    browser.dlc = vec![entry];
    build(&browser).rows[0].rest[1].clone()
}

#[test]
fn the_state_reads_disabled_installed_owned_or_not_owned() {
    assert_eq!(
        state(dlc(true, true, true)),
        Seg::new("[disabled]", Tone::Disabled)
    );
    assert_eq!(
        state(dlc(true, true, false)),
        Seg::new("[installed]", Tone::Good)
    );
    assert_eq!(
        state(dlc(true, false, false)),
        Seg::new("[owned]", Tone::Value)
    );
    assert_eq!(
        state(dlc(false, false, false)),
        Seg::new("[not owned]", Tone::Dim)
    );
}

#[test]
fn the_highlight_follows_the_index() {
    let mut browser = Browser::new(vec![]);
    browser.dlc = vec![dlc(true, false, false), dlc(true, false, false)];
    browser.dlc_index = 1;
    let vm = build(&browser);
    assert!(!vm.rows[0].selected);
    assert!(vm.rows[1].selected);
    assert_eq!(vm.rows[0].label, Seg::new("Pack", Tone::Value));
}

#[test]
fn none_says_so_and_the_title_names_the_keys() {
    let vm = build(&Browser::new(vec![]));
    assert!(vm.rows.is_empty());
    assert_eq!(vm.empty, "No DLC.");
    assert!(vm.title.starts_with("DLC ("));
    assert!(vm.title.contains("enable") && vm.title.contains("disable"));
}
