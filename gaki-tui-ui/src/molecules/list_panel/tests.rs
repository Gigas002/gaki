use super::*;
use crate::tokens::Tone;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;

fn render(props: &Props, w: u16, h: u16) -> Buffer {
    let theme = Theme::default();
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(|f| draw(f, f.area(), &theme, props)).unwrap();
    terminal.backend().buffer().clone()
}

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

fn props(rows: usize, selected: Option<usize>) -> Props {
    Props {
        title: "List".into(),
        rows: (0..rows)
            .map(|i| Item::from(vec![Seg::new(format!("r{i}"), Tone::Value)]))
            .collect(),
        selected,
        footer: vec![vec![Seg::new("keys", Tone::Dim)]],
    }
}

#[test]
fn rows_over_a_blank_line_and_the_footer() {
    let buf = render(&props(2, None), 12, 7);
    assert!(row(&buf, 0).starts_with("╭List"));
    assert_eq!(row(&buf, 1), "│r0        │");
    assert_eq!(row(&buf, 4), "│          │");
    assert_eq!(row(&buf, 5), "│keys      │");
}

#[test]
fn the_list_scrolls_to_the_selected_row() {
    // 8 rows: 6 inside, 2 for the footer, 4 for the list.
    let buf = render(&props(10, Some(7)), 12, 8);
    assert_eq!(row(&buf, 1), "│r4        │");
    assert_eq!(row(&buf, 4), "│r7        │");
}

#[test]
fn an_item_can_span_lines() {
    let p = Props {
        title: "List".into(),
        rows: vec![Item {
            lines: vec![
                vec![Seg::new("a", Tone::Value)],
                vec![Seg::new("b", Tone::Dim)],
            ],
        }],
        selected: None,
        footer: vec![],
    };
    let buf = render(&p, 8, 5);
    assert_eq!(row(&buf, 1), "│a     │");
    assert_eq!(row(&buf, 2), "│b     │");
}
