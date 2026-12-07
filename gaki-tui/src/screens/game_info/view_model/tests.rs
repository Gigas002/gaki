use super::*;

fn view() -> GameInfoView {
    let info = GameInfo {
        details: Default::default(),
        extended: None,
        dlc_count: 0,
    };
    GameInfoView::with_details(620, "Portal 2", info)
}

#[test]
fn the_title_and_the_shown_tab() {
    let view = GameInfoView {
        tab: InfoTab::Checks,
        ..view()
    };
    let vm = build(&view);
    assert_eq!(vm.title, "Game info · Portal 2");
    let selected: Vec<&str> = vm
        .tabs
        .iter()
        .filter(|s| s.tone == Tone::Selection)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(selected, [format!(" {} ", InfoTab::Checks.label())]);
    assert_eq!(vm.body[0], heading("DRM tickets"));
}

#[test]
fn a_field_pads_its_label() {
    let segs = field("Price", "$9.99");
    assert_eq!(segs[0].text.chars().count(), LABEL_WIDTH);
    assert_eq!(segs[0].tone, Tone::Label);
    assert_eq!(segs[1], Seg::new("$9.99", Tone::Value));
}

#[test]
fn a_check_marks_ok_and_not() {
    let ok = check(
        "Ticket",
        &CheckLine {
            ok: true,
            text: "yes".into(),
        },
    );
    assert_eq!(ok[0], Seg::new("✓ ", Tone::Good));
    let bad = check(
        "Ticket",
        &CheckLine {
            ok: false,
            text: "no".into(),
        },
    );
    assert_eq!(bad[0], Seg::new("✗ ", Tone::Warning));
}

#[test]
fn the_folder_prompt_replaces_the_keys() {
    let view = GameInfoView {
        dir_input: Some("/tmp/x".into()),
        ..view()
    };
    let vm = build(&view);
    assert_eq!(vm.footer[0][1], Seg::new("/tmp/x", Tone::Accent));
}
