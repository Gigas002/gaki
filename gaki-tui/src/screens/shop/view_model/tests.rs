use super::*;
use gaki_tui_ui::molecules::list_panel::Item;

#[test]
fn an_empty_search_says_how_to_search() {
    let view = ShopView::default();
    let vm = build(&view);
    assert!(vm.title.starts_with("Steam Store · ["));
    assert_eq!(
        vm.rows,
        vec![Item::from(dim("Type a title and press Enter."))]
    );
    assert_eq!(vm.selected, None);
}

#[test]
fn a_game_row_marks_the_discount_and_the_review() {
    let row = GameRow {
        app_id: 620,
        name: "Portal 2".into(),
        is_free: false,
        price: Some("$9.99".into()),
        discount_pct: 50,
        review: Some("Positive".into()),
    };
    let segs = game_row(&row, true);
    assert_eq!(segs[0], Seg::new("▶ ", Tone::Selection));
    assert_eq!(segs[1], Seg::new(format!("{:<9}", 620), Tone::Dim));
    assert_eq!(segs[3], Seg::new("  $9.99", Tone::Accent));
    assert_eq!(segs[4], Seg::new(" -50%", Tone::Good));
    assert_eq!(segs[5], Seg::new("  Positive", Tone::Dim));
    let free = GameRow {
        is_free: true,
        discount_pct: 0,
        review: None,
        ..row
    };
    assert_eq!(game_row(&free, false)[3], Seg::new("  Free", Tone::Accent));
}

#[test]
fn the_search_prompt_replaces_the_keys() {
    let view = ShopView {
        search_input: Some("por".into()),
        ..ShopView::default()
    };
    let vm = build(&view);
    assert_eq!(vm.footer[0][1], Seg::new("por", Tone::Accent));
    assert_eq!(vm.footer.len(), 2);
}
