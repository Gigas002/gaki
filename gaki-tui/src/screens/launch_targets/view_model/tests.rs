use super::*;

fn target(platform: &str, available: bool, default: bool, missing: Option<&str>) -> LaunchTarget {
    LaunchTarget {
        platform: platform.into(),
        available,
        default,
        missing: missing.map(Into::into),
        ..Default::default()
    }
}

#[test]
fn rows_mark_the_default_and_what_is_missing() {
    let mut browser = Browser::new(vec![]);
    browser.launch_targets = vec![
        target("linux", true, true, None),
        target("windows", false, false, Some("build")),
        target("windows", false, false, None),
    ];
    let vm = build(&browser);
    assert_eq!(vm.title, "Play as…");
    assert_eq!(vm.lines[0][0], Seg::new("▶ ", Tone::Selection));
    assert_eq!(vm.lines[0][2], Seg::new("  [default]", Tone::Accent));
    assert_eq!(vm.lines[1][1].tone, Tone::Dim);
    assert_eq!(vm.lines[1][2], Seg::new("  (missing: build)", Tone::Dim));
    assert_eq!(
        vm.lines[2][2],
        Seg::new("  (missing: unavailable)", Tone::Dim)
    );
}

#[test]
fn the_last_line_is_the_status_or_the_keys() {
    let mut browser = Browser::new(vec![]);
    let vm = build(&browser);
    assert_eq!(vm.lines[0], vec![Seg::new("No launch targets.", Tone::Dim)]);
    assert!(vm.lines[1].is_empty());
    let keys = hints(&[
        (key_of(LaunchTargetsAction::Launch), "launch"),
        ("Esc".to_string(), "close"),
    ]);
    assert_eq!(vm.lines[2], vec![Seg::new(keys, Tone::Dim)]);
    browser.launch_targets_status = "Starting…".into();
    assert_eq!(
        build(&browser).lines[2],
        vec![Seg::new("Starting…", Tone::Dim)]
    );
}
