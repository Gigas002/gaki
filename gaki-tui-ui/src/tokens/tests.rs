use super::*;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[test]
fn an_empty_file_is_the_default_theme() {
    assert_eq!(
        Theme::from_file(ThemeFile::default()).unwrap(),
        Theme::default()
    );
}

#[test]
fn defaults_are_the_steam_look() {
    let theme = Theme::default();
    assert_eq!(theme.palette.accent, rgb(0x66, 0xc0, 0xf4));
    assert_eq!(
        theme.styles.selection,
        Style::default()
            .fg(theme.palette.bg_dark)
            .bg(theme.palette.accent)
            .add_modifier(Modifier::BOLD)
    );
    assert_eq!(theme.widgets.border_type, BorderType::Rounded);
    assert_eq!(theme.widgets.highlight_symbol, "▶ ");
}

#[test]
fn colours_are_hex_argb_or_rgb() {
    assert_eq!(hex_color("ff102030"), Some(rgb(0x10, 0x20, 0x30)));
    assert_eq!(hex_color("#102030"), Some(rgb(0x10, 0x20, 0x30)));
    assert_eq!(hex_color("#FFFFFFFF"), Some(rgb(255, 255, 255)));
    assert_eq!(hex_color("00ffffff"), Some(Color::Reset), "transparent");
    assert_eq!(
        hex_color("80ffffff"),
        Some(rgb(128, 128, 128)),
        "half alpha mixes toward black"
    );
    for bad in ["red", "fff", "1234567", "+1102030", "gg102030", "", "#"] {
        assert_eq!(hex_color(bad), None, "{bad}");
    }
}

#[test]
fn names_find_their_colours_and_styles() {
    let theme = Theme::default();
    assert_eq!(theme.palette.named("warn"), Some(theme.palette.warn));
    assert_eq!(theme.palette.named("nope"), None);
    assert_eq!(
        theme.styles.named("selection"),
        Some(theme.styles.selection)
    );
    assert_eq!(Palette::NAMES.len(), 9);
    assert!(Styles::NAMES.contains(&"qr"));
}

#[test]
fn a_tone_is_its_styles_name() {
    let theme = Theme::default();
    assert_eq!(theme.styles.of(Tone::Plain), Style::default());
    assert_eq!(theme.styles.of(Tone::Dim), theme.styles.dim);
    assert_eq!(theme.styles.of(Tone::TabActive), theme.styles.tab_active);
}
