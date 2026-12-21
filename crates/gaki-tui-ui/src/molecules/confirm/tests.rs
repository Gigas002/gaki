use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;

#[test]
fn the_question_over_the_keys_in_a_danger_panel() {
    let theme = Theme::default();
    let mut terminal = Terminal::new(TestBackend::new(30, 5)).unwrap();
    terminal
        .draw(|f| f.render_widget(render(&theme, "Remove it?"), f.area()))
        .unwrap();
    let buf = terminal.backend().buffer();
    let row = |y: u16| (0..30).map(|x| buf[(x, y)].symbol()).collect::<String>();
    assert!(row(0).starts_with("╭Confirm"));
    assert_eq!(row(1), "│         Remove it?         │");
    assert_eq!(row(3), "│  [y] confirm   [n] cancel  │");
    assert_eq!(buf[(0, 0)].fg, theme.palette.warn);
}
