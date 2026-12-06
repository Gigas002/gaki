use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn lines(paragraph: Paragraph<'static>, w: u16, h: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal
        .draw(|f| f.render_widget(paragraph, f.area()))
        .unwrap();
    let buf = terminal.backend().buffer();
    (0..h)
        .map(|y| (0..w).map(|x| buf.cell((x, y)).unwrap().symbol()).collect())
        .collect()
}

#[test]
fn a_prompt_shows_label_value_caret_and_status() {
    let theme = Theme::default();
    let rows = lines(
        prompt_overlay(&theme, "Path:", "/mnt", "busy", "Move"),
        20,
        7,
    );
    assert!(rows[0].starts_with("╭Move"));
    assert!(rows[1].contains("Path:"));
    assert!(rows[2].contains("/mnt_"));
    assert!(rows[4].contains("busy"));
}

#[test]
fn a_prompt_without_status_has_no_status_line() {
    let theme = Theme::default();
    let rows = lines(prompt_overlay(&theme, "Name:", "", "", "Add"), 20, 6);
    assert!(rows[3].trim_matches(['│', ' ']).is_empty());
}

#[test]
fn a_paneled_paragraph_frames_its_content() {
    let theme = Theme::default();
    let rows = lines(paneled_paragraph(&theme, "hello", "List".into()), 12, 3);
    assert!(rows[0].starts_with("╭List"));
    assert_eq!(&rows[1], "│hello     │");
}
