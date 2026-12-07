use super::*;
use crate::tokens::Tone;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn rows(paragraph: Paragraph<'static>, w: u16, h: u16) -> Vec<String> {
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
fn a_paneled_paragraph_frames_its_content() {
    let theme = Theme::default();
    let r = rows(paneled_paragraph(&theme, "hello", "List".into()), 12, 3);
    assert!(r[0].starts_with("╭List"));
    assert_eq!(&r[1], "│hello     │");
}

#[test]
fn a_text_panel_draws_its_rows_of_pieces() {
    let theme = Theme::default();
    let lines = vec![
        vec![Seg::new("a", Tone::Value), Seg::new(" b", Tone::Dim)],
        vec![Seg::new("c", Tone::Plain)],
    ];
    let r = rows(text_panel(&theme, "T".into(), &lines), 8, 4);
    assert_eq!(&r[1], "│a b   │");
    assert_eq!(&r[2], "│c     │");
}
