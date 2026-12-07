use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn lines_are_centred() {
    let vm = WalletVm {
        title: "W".into(),
        lines: vec![Seg::new("", Tone::Plain), Seg::new("1.00", Tone::Heading)],
    };
    let buf = draw_on(12, 4, |f| draw(f, f.area(), &vm));
    assert_eq!(row(&buf, 2), "│   1.00   │");
    assert_eq!(buf[(4, 2)].fg, theme::heading().fg.unwrap());
}
