use super::*;
use gaki_app::store::PriceQuote;

fn quote(country: &str, price: Option<&str>, discount: i32) -> PriceQuote {
    PriceQuote {
        country: country.into(),
        available: true,
        is_free: false,
        price: price.map(Into::into),
        price_cents: None,
        original_price: Some("20".into()),
        original_price_cents: None,
        discount_pct: discount,
        discount_end: None,
        discount_end_date: None,
        purchase_options: Vec::new(),
        error: None,
    }
}

#[test]
fn the_bar_marks_the_shown_section() {
    let bar = section_bar(Section::Reviews);
    let marked: Vec<&str> = bar
        .iter()
        .filter(|s| s.tone == Tone::Selection)
        .map(|s| s.text.as_str())
        .collect();
    assert_eq!(marked, [format!(" {} ", Section::Reviews.label())]);
}

#[test]
fn a_price_row_shows_the_discount_only_on_sale() {
    let prices = Prices {
        name: "X".into(),
        regions: vec![quote("US", Some("10"), 50), quote("DE", Some("9"), 0)],
    };
    let lines = price_lines(&prices);
    assert_eq!(lines[0][0].tone, Tone::Label);
    assert_eq!(lines[1][2], Seg::new(format!("{:<9}", "-50%"), Tone::Good));
    assert_eq!(lines[1][3], Seg::new(format!("{:<16}", "20"), Tone::Dim));
    assert_eq!(lines[2][2], Seg::new(format!("{:<9}", ""), Tone::Good));
}

#[test]
fn loading_and_failures_say_what() {
    let loading: Option<&Load<u32>> = None;
    assert_eq!(loaded(loading, "x", |_| vec![]), vec![dim("Loading x…")]);
    let failed = Load::<u32>::Failed("no".into());
    assert_eq!(
        loaded(Some(&failed), "x", |_| vec![]),
        vec![warn("Couldn't load x: no")]
    );
}

#[test]
fn thousands_groups_digits() {
    assert_eq!(thousands(1234567), "1,234,567");
    assert_eq!(thousands(-1000), "-1,000");
    assert_eq!(thousands(999), "999");
}

#[test]
fn the_composer_counts_characters_and_ends_with_a_caret() {
    let composer = ReviewComposer {
        draft: ReviewDraft {
            text: "ab\ncd".into(),
            voted_up: true,
            is_public: true,
            language: None,
            received_compensation: false,
            comments_disabled: false,
        },
        replaces: false,
        confirming: false,
    };
    let lines = composer_lines(&composer);
    assert!(
        lines[1]
            .iter()
            .any(|s| s.text == format!("  5/{}", ReviewDraft::MAX_CHARS))
    );
    let last = lines.last().unwrap();
    assert_eq!(
        last,
        &vec![Seg::new("cd", Tone::Accent), Seg::new("_", Tone::Key)]
    );
}
