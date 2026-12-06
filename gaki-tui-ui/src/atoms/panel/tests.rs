use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::widgets::{BorderType, Paragraph};

fn draw(block: Block<'static>) -> ratatui::buffer::Buffer {
    let mut terminal = Terminal::new(TestBackend::new(12, 3)).unwrap();
    terminal
        .draw(|f| f.render_widget(Paragraph::new("x").block(block), f.area()))
        .unwrap();
    terminal.backend().buffer().clone()
}

#[test]
fn a_panel_has_the_themes_border_title_and_fill() {
    let theme = Theme::default();
    let buf = draw(panel(&theme, "Title".into()));
    assert_eq!(buf.cell((0, 0)).unwrap().symbol(), "╭");
    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.palette.border);
    assert_eq!(buf.cell((1, 0)).unwrap().symbol(), "T");
    assert_eq!(buf.cell((1, 0)).unwrap().fg, theme.palette.accent);
    assert_eq!(buf.cell((5, 1)).unwrap().bg, theme.palette.bg);
}

#[test]
fn the_border_type_comes_from_the_theme() {
    let mut theme = Theme::default();
    theme.widgets.border_type = BorderType::Double;
    assert_eq!(
        draw(panel(&theme, "T".into()))
            .cell((0, 0))
            .unwrap()
            .symbol(),
        "╔"
    );
}

#[test]
fn a_danger_panel_borders_in_the_warning_colour() {
    let theme = Theme::default();
    let buf = draw(danger_panel(&theme, "Sure?".into()));
    assert_eq!(buf.cell((0, 0)).unwrap().fg, theme.palette.warn);
    assert_eq!(buf.cell((1, 0)).unwrap().fg, theme.palette.warn);
}

#[test]
fn a_transparent_panel_leaves_the_fill_alone() {
    let theme = Theme::default();
    let buf = draw(transparent_panel(&theme, "Art".into()));
    assert_eq!(buf.cell((5, 1)).unwrap().bg, ratatui::style::Color::Reset);
}
