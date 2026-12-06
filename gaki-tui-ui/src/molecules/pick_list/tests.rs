use super::*;
use crate::tokens::Tone;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;

fn draw(props: &Props, w: u16, h: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    let theme = Theme::default();
    terminal
        .draw(|f| f.render_widget(render(&theme, props), f.area()))
        .unwrap();
    terminal.backend().buffer().clone()
}

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

#[test]
fn the_highlighted_row_is_marked_and_in_the_selection_style() {
    let theme = Theme::default();
    let props = Props {
        title: "Pick".into(),
        rows: vec![
            Row {
                selected: false,
                label: Seg::new("A", Tone::Good),
                rest: vec![Seg::new("  1", Tone::Dim)],
            },
            Row {
                selected: true,
                label: Seg::new("B", Tone::Good),
                rest: vec![],
            },
        ],
        empty: String::new(),
    };
    let buf = draw(&props, 12, 4);
    assert_eq!(row(&buf, 1), "│  A  1    │");
    assert_eq!(row(&buf, 2), "│▶ B       │");
    assert_eq!(buf[(3, 1)].fg, theme.styles.good.fg.unwrap());
    assert_eq!(buf[(3, 2)].fg, theme.styles.selection.fg.unwrap());
    assert_eq!(buf[(6, 1)].fg, theme.styles.dim.fg.unwrap());
}

#[test]
fn no_rows_shows_the_empty_message() {
    let props = Props {
        title: "Pick".into(),
        rows: vec![],
        empty: "None.".into(),
    };
    assert_eq!(row(&draw(&props, 10, 3), 1), "│None.   │");
}
