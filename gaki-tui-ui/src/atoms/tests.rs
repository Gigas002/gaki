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

#[test]
fn rows_line_up_with_or_without_the_marker() {
    assert_eq!(selection_marker(true), "▶ ");
    assert_eq!(selection_marker(false), "  ");
}

#[test]
fn an_empty_list_has_one_dim_row() {
    assert_eq!(empty_list_rows(&Theme::default(), "No DLC.").len(), 1);
}

#[test]
fn a_centred_area_is_the_given_share() {
    let area = Rect::new(0, 0, 100, 50);
    // The odd row of the margin goes above.
    assert_eq!(centered_rect(60, 50, area), Rect::new(20, 13, 60, 25));
}
