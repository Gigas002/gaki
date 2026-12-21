use super::*;
use crate::app::steam::Wallet;

#[test]
fn the_balance_then_the_country() {
    let mut browser = Browser::new(vec![]);
    browser.wallet_info = Some(Wallet {
        formatted: "12.34 EUR".into(),
        country: "DE".into(),
        ..Default::default()
    });
    let vm = build(&browser);
    assert_eq!(vm.lines[1], Seg::new("12.34 EUR", Tone::Heading));
    assert_eq!(vm.lines[3], Seg::new("DE", Tone::Dim));
}

#[test]
fn no_country_no_line() {
    let mut browser = Browser::new(vec![]);
    browser.wallet_info = Some(Wallet::default());
    assert_eq!(build(&browser).lines.len(), 3);
}

#[test]
fn without_a_balance_it_is_unavailable() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.lines[1], Seg::new("unavailable", Tone::Dim));
    assert_eq!(vm.title, "Steam Wallet — press any key to close");
}
