use super::*;

fn runtime(name: &str, official: bool, installed: bool, is_default: bool) -> ProtonRuntime {
    ProtonRuntime {
        name: name.into(),
        official,
        installed,
        is_default,
    }
}

#[test]
fn rows_mark_the_default_over_installed() {
    let mut browser = Browser::new(vec![]);
    browser.protons = vec![
        runtime("A", true, true, true),
        runtime("B", false, true, false),
        runtime("C", true, false, false),
    ];
    let vm = build(&browser);
    assert_eq!(vm.rows[0].rest[1], Seg::new("[default]", Tone::Heading));
    assert_eq!(vm.rows[1].rest[1], Seg::new("[installed]", Tone::Good));
    assert!(vm.rows[2].rest.is_empty());
    assert_eq!(vm.rows[2].label, Seg::new("C", Tone::Dim));
    assert_eq!(vm.empty, "No runtimes.");
}

#[test]
fn the_title_offers_uninstall_only_for_an_installed_official_runtime() {
    let uninstall = key_of(ProtonAction::Uninstall);
    let mut browser = Browser::new(vec![]);
    browser.protons = vec![
        runtime("A", true, true, false),
        runtime("B", false, true, false),
    ];
    let first = build(&browser).title;
    browser.proton_index = 1;
    let second = build(&browser).title;
    assert!(second.starts_with("Proton runtimes ("));
    assert!(!second.contains(&format!("[{uninstall}] uninstall")));
    assert_eq!(
        first.contains(&format!("[{uninstall}] uninstall")),
        cfg!(feature = "install")
    );
}
