use super::*;
use crate::app::steam::PinState;

fn manifest(depot_id: u32, name: Option<&str>, manifest_id: u64) -> DepotManifestInfo {
    DepotManifestInfo {
        depot_id,
        depot_name: name.map(Into::into),
        manifest_id,
        size: 1024,
        ..Default::default()
    }
}

#[test]
fn the_pin_state_path_and_rows() {
    let mut browser = Browser::new(vec![]);
    let mut pinned = std::collections::BTreeMap::new();
    pinned.insert("1".to_string(), 10);
    pinned.insert("2".to_string(), 99);
    browser.versions_available = Some(PinState {
        pinned: true,
        install_path: Some("/g".into()),
        pinned_manifests: pinned,
        ..Default::default()
    });
    browser.versions_manifests = vec![
        manifest(1, Some("Content"), 10),
        manifest(2, None, 20),
        manifest(3, Some(""), 30),
    ];
    let vm = build(&browser);
    assert_eq!(vm.title, "Versions & pinning");
    assert_eq!(
        vm.lines[0][1],
        Seg::new("PINNED (updates held)", Tone::ItemFailed)
    );
    assert_eq!(vm.lines[1][1], Seg::new("/g", Tone::Dim));
    assert_eq!(vm.lines[3][1], Seg::new("Content (1)", Tone::Selection));
    assert_eq!(vm.lines[3][6], Seg::new(" · pinned", Tone::Warning));
    assert_eq!(vm.lines[4][1], Seg::new("2", Tone::Value));
    assert_eq!(vm.lines[4][6], Seg::new(" · pinned 99", Tone::Warning));
    assert_eq!(vm.lines[5][1].text, "3");
    assert_eq!(vm.lines[5][6].text, "");
}

#[test]
fn the_downgrade_prompt_replaces_the_keys() {
    let mut browser = Browser::new(vec![]);
    browser.versions_manifests = vec![manifest(5, None, 1)];
    browser.versions_input = Some("42".into());
    let vm = build(&browser);
    let n = vm.lines.len();
    assert_eq!(vm.lines[n - 3][1], Seg::new("42", Tone::Accent));
    assert_eq!(
        vm.lines[n - 2],
        vec![Seg::new("Enter to start · Esc to cancel", Tone::Dim)]
    );
    assert!(vm.lines[n - 1][0].text.starts_with("Older ids: "));
}

#[test]
fn nothing_to_show_says_why() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.lines[0][1], Seg::new("not pinned", Tone::Dim));
    assert_eq!(
        vm.lines[2][0].text,
        "No depot manifests (the game may not be installed or owned)."
    );
    assert!(vm.lines[4][0].text.contains("pin"));
}
