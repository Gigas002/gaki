//! Draws the screens before the library: the top pane over the 3-row help box. Text
//! boxes are drawn as they are; the splash picks the largest picture that fits its
//! pane, and the QR code is drawn as scannable blocks, or says how large the terminal
//! must be.

use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::view_model::{Align, InfoBox, LoginVm, SPLASH, Top};
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// The splash picture in braille art, largest first: the splash shows the
/// largest that fits.
const ARTS: [&str; 4] = [
    include_str!("../../../../assets/splash_art_144.txt"),
    include_str!("../../../../assets/splash_art_112.txt"),
    include_str!("../../../../assets/splash_art_88.txt"),
    include_str!("../../../../assets/splash_art_60.txt"),
];

/// The top pane over the help box.
pub fn layout() -> Layout {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(2), Constraint::Length(3)])
}

/// Draw `vm` over the whole frame.
pub fn draw(frame: &mut Frame, vm: &LoginVm) {
    let placement = layout().split(frame.area());
    let top = placement[0];
    match &vm.top {
        Top::Box(info) => frame.render_widget(infobox(info), top),
        Top::Splash => frame.render_widget(splash(top), top),
        Top::Qr(url) => frame.render_widget(qr(url.clone(), top), top),
        Top::Empty => {}
    }
    frame.render_widget(infobox(&vm.help), placement[1]);
}

/// A titled box of text in a panel.
pub fn infobox(info: &InfoBox) -> Paragraph<'static> {
    let alignment = match info.align {
        Align::Left => Alignment::Left,
        Align::Center => Alignment::Center,
    };
    Paragraph::new(info.content.clone())
        .style(theme::base())
        .alignment(alignment)
        .block(theme::panel(info.title.clone()))
}

/// The splash, centred vertically in `area` so it keeps clear of the
/// panel's borders: the picture over the wordmark, or as much of that as
/// fits.
fn splash(area: Rect) -> Paragraph<'static> {
    let inner = usize::from(area.height.saturating_sub(2));
    let text = splash_text(inner, usize::from(area.width.saturating_sub(2)));
    let padding = inner.saturating_sub(text.lines().count()) / 2;
    infobox(&InfoBox {
        title: "gaki".to_string(),
        content: format!("{}{text}", "\n".repeat(padding)),
        align: Align::Center,
    })
}

/// The largest splash that fits in `rows` lines of `cols` columns: the
/// largest picture that fits over the wordmark, else the largest that fits
/// alone, else the wordmark alone.
fn splash_text(rows: usize, cols: usize) -> String {
    let word = SPLASH.lines().count();
    let fits = |art: &str, extra: usize| art.lines().count() + extra <= rows && width(art) <= cols;
    if let Some(art) = ARTS.iter().find(|art| fits(art, 1 + word)) {
        format!("{art}\n{SPLASH}")
    } else if let Some(art) = ARTS.iter().find(|art| fits(art, 0)) {
        art.to_string()
    } else {
        SPLASH.to_string()
    }
}

fn width(block: &str) -> usize {
    block.lines().map(|l| l.chars().count()).max().unwrap_or(0)
}

/// The QR-login page for a pane of size `area`: the current challenge as
/// scannable blocks (black modules on white, quiet zone included),
/// centred. When the pane is too small to hold the whole code, it says how
/// large the terminal must be instead of drawing a clipped, unscannable
/// code.
pub fn qr(qr: Option<String>, area: Rect) -> Paragraph<'static> {
    let panel = theme::panel("Scan with the Steam Mobile app ([Esc] cancel, [q] quit)".into());
    let Some(url) = qr else {
        return Paragraph::new("Generating QR code...")
            .alignment(Alignment::Center)
            .block(panel);
    };
    let Some(code) = render_qr_string(&url) else {
        return Paragraph::new(format!("(could not render the QR code)\n{url}"))
            .alignment(Alignment::Center)
            .block(panel);
    };
    let lines: Vec<&str> = code.lines().collect();
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0) as u16;
    let height = lines.len() as u16;
    // The panel border takes one cell on every side.
    let (inner_w, inner_h) = (area.width.saturating_sub(2), area.height.saturating_sub(2));
    if width > inner_w || height > inner_h {
        // The help box below the pane takes 3 rows.
        return Paragraph::new(format!(
            "The QR code needs a terminal of at least {}×{}.\nEnlarge the window, or press [Esc] and sign in with a password.",
            width + 2,
            height + 2 + 3
        ))
        .alignment(Alignment::Center)
        .block(panel);
    }
    let qr_style = theme::qr();
    let top = (inner_h - height) / 2;
    let text: Vec<Line<'static>> = std::iter::repeat_n(Line::raw(""), top as usize)
        .chain(
            lines
                .into_iter()
                .map(|l| Line::from(Span::styled(l.to_string(), qr_style))),
        )
        .collect();
    Paragraph::new(text)
        .alignment(Alignment::Center)
        .block(panel)
}

/// Render a challenge URL as a terminal QR code, two modules per cell
/// vertically, with the standard quiet zone. Dark modules are block glyphs,
/// so it must be drawn dark-on-light.
fn render_qr_string(url: &str) -> Option<String> {
    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    Some(
        code.render::<qrcode::render::unicode::Dense1x2>()
            .quiet_zone(true)
            .build(),
    )
}
