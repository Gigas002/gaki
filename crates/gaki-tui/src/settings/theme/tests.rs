use super::*;
use gaki_tui_ui::tokens::{Palette, Styles};
use ratatui::style::{Color, Modifier};
use ratatui::widgets::BorderType;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(r, g, b)
}

#[test]
fn an_empty_file_is_the_default_theme() {
    assert_eq!(parse("").unwrap(), Theme::default());
}

#[test]
fn the_palette_flows_into_the_default_styles() {
    let theme = parse("[palette]\naccent = \"ff112233\"\n").unwrap();
    assert_eq!(theme.palette.accent, rgb(0x11, 0x22, 0x33));
    assert_eq!(theme.styles.accent.fg, Some(rgb(0x11, 0x22, 0x33)));
    assert_eq!(theme.styles.selection.bg, Some(rgb(0x11, 0x22, 0x33)));
    // Untouched entries keep their defaults.
    assert_eq!(theme.palette.warn, Palette::default().warn);
}

#[test]
fn a_style_changes_only_what_it_names() {
    let theme = parse(
        "[styles]\nselection = { bg = \"warn\", bold = false, underlined = true }\n\
         dim = { fg = \"#404040\" }\n",
    )
    .unwrap();
    let default = Theme::default();
    let selection = theme.styles.selection;
    assert_eq!(selection.fg, default.styles.selection.fg, "fg kept");
    assert_eq!(selection.bg, Some(default.palette.warn), "a palette name");
    assert!(!selection.add_modifier.contains(Modifier::BOLD));
    assert!(selection.add_modifier.contains(Modifier::UNDERLINED));
    assert_eq!(theme.styles.dim.fg, Some(rgb(0x40, 0x40, 0x40)));
}

#[test]
fn widgets_take_a_border_type_and_symbol() {
    let theme = parse("[widgets]\nborder_type = \"double\"\nhighlight_symbol = \"> \"\n").unwrap();
    assert_eq!(theme.widgets.border_type, BorderType::Double);
    assert_eq!(theme.widgets.highlight_symbol, "> ");
    let err = parse("[widgets]\nborder_type = \"wavy\"\n").unwrap_err();
    assert!(err.contains("widgets.border_type"), "{err}");
}

#[test]
fn mistakes_are_named() {
    let err = parse("[palette]\naccent = \"blue\"\n").unwrap_err();
    assert!(
        err.contains("palette.accent") && err.contains("hex"),
        "{err}"
    );
    // The palette has no palette names to refer to.
    assert!(parse("[palette]\naccent = \"warn\"\n").is_err());
    let err = parse("[styles]\nvalue = { fg = \"nope\" }\n").unwrap_err();
    assert!(err.contains("styles.value") && err.contains("fg"), "{err}");
    // Unknown names are typos, not silently ignored.
    assert!(parse("[palette]\naccnet = \"ffffff\"\n").is_err());
    assert!(parse("[styles]\nselected = { bold = true }\n").is_err());
    assert!(parse("[styles]\nvalue = { colour = \"ffffff\" }\n").is_err());
    assert!(parse("[colours]\n").is_err());
}

#[test]
fn a_missing_file_is_the_default_unless_named() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("theme.toml");
    assert_eq!(load(&path, false).unwrap(), Theme::default());
    let err = load(&path, true).unwrap_err();
    assert!(err.to_string().starts_with(&path.display().to_string()));
}

#[test]
fn a_broken_file_names_the_path() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("theme.toml");
    std::fs::write(&path, "[styles]\nkey = { fg = \"zz\" }\n").unwrap();
    let err = load(&path, false).unwrap_err().to_string();
    assert!(
        err.contains("theme.toml") && err.contains("styles.key"),
        "{err}"
    );
}

#[test]
fn the_example_theme_is_the_default() {
    let text = include_str!("../../../../../examples/theme.toml");
    assert_eq!(parse(text).unwrap(), Theme::default());
}

#[test]
fn the_example_theme_lists_every_name() {
    let text = include_str!("../../../../../examples/theme.toml");
    let table: toml::Table = toml::from_str(text).unwrap();
    for (section, names) in [("palette", Palette::NAMES), ("styles", Styles::NAMES)] {
        let listed = table[section].as_table().unwrap();
        for name in names {
            assert!(listed.contains_key(*name), "{section}.{name} missing");
        }
    }
    let widgets = table["widgets"].as_table().unwrap();
    assert!(widgets.contains_key("border_type") && widgets.contains_key("highlight_symbol"));
}
