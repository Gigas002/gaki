use super::*;

fn achievement(name: &str, unlocked: bool, visible: bool) -> Achievement {
    Achievement {
        name: name.into(),
        unlocked,
        visible,
        rarity: 12.34,
        ..Default::default()
    }
}

#[test]
fn the_title_counts_the_unlocked_ones() {
    let mut browser = Browser::new(vec![]);
    browser.achievements = vec![achievement("A", true, true), achievement("B", false, true)];
    assert_eq!(build(&browser).title, "Achievements (1 unlocked / 2)");
}

#[test]
fn none_says_so() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.title, "Achievements (0 unlocked / 0)");
    assert_eq!(
        vm.lines,
        vec![vec![Seg::new("No achievements.", Tone::Plain)]]
    );
}

#[test]
fn rows_mark_unlocked_hidden_and_rarity() {
    let mut browser = Browser::new(vec![]);
    browser.achievements = vec![
        achievement("Won", true, false),
        achievement("Secret", false, false),
        achievement("", false, false),
    ];
    let vm = build(&browser);
    assert_eq!(
        vm.lines[0],
        vec![
            Seg::new("✓ ", Tone::Good),
            Seg::new("Won", Tone::Value),
            Seg::new(" (12.3%)", Tone::Dim)
        ]
    );
    assert_eq!(vm.lines[1][1], Seg::new("Secret (hidden)", Tone::Dim));
    assert_eq!(vm.lines[2][1], Seg::new("(hidden)", Tone::Dim));
}

#[test]
fn rows_start_at_the_scroll_position() {
    let mut browser = Browser::new(vec![]);
    browser.achievements = vec![achievement("A", true, true), achievement("B", true, true)];
    browser.ach_scroll = 1;
    let vm = build(&browser);
    assert_eq!(vm.lines.len(), 1);
    assert_eq!(vm.lines[0][1].text, "B");
}
