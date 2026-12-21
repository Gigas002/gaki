//! Draws the Game info overlay: the tab bar, the body wrapped (fields hang under their
//! value) and scrolled, and the footer.

use gaki_tui_ui::atoms::text::{Seg, line};
use gaki_tui_ui::tokens::Tone;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::view_model::{GameInfoVm, LABEL_WIDTH};
use crate::ui::theme;

#[cfg(test)]
mod tests;

fn lines(rows: &[Vec<Seg>]) -> Vec<Line<'static>> {
    rows.iter().map(|segs| line(theme::get(), segs)).collect()
}

/// Wrap each field line (a label and a value) that's wider than `width` at word breaks,
/// with the continuation lines under the value instead of under the label. Other lines
/// are left to the paragraph's own wrapping.
pub fn hang(rows: &[Vec<Seg>], width: usize) -> Vec<Vec<Seg>> {
    let room = width.saturating_sub(LABEL_WIDTH);
    if room < 10 {
        return rows.to_vec();
    }
    let mut out = Vec::with_capacity(rows.len());
    for segs in rows {
        let is_field = segs.len() == 2
            && segs[0].tone == Tone::Label
            && segs[0].text.chars().count() == LABEL_WIDTH;
        if !is_field || line(theme::get(), segs).width() <= width {
            out.push(segs.clone());
            continue;
        }
        let mut parts: Vec<String> = vec![String::new()];
        for word in segs[1].text.split(' ') {
            let Some(part) = parts.last_mut() else {
                break;
            };
            let needed =
                part.chars().count() + usize::from(!part.is_empty()) + word.chars().count();
            if !part.is_empty() && needed > room {
                parts.push(word.to_string());
            } else {
                if !part.is_empty() {
                    part.push(' ');
                }
                part.push_str(word);
            }
        }
        for (i, part) in parts.into_iter().enumerate() {
            let head = if i == 0 {
                segs[0].clone()
            } else {
                Seg::new(" ".repeat(LABEL_WIDTH), Tone::Plain)
            };
            out.push(vec![head, Seg::new(part, segs[1].tone)]);
        }
    }
    out
}

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &GameInfoVm) {
    let block = theme::panel(vm.title.clone());
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new("").block(block).style(theme::base()), area);
    let [bar, _, body, footer] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(line(theme::get(), &vm.tabs)).style(theme::base()),
        bar,
    );
    let paragraph = Paragraph::new(lines(&hang(&vm.body, usize::from(body.width))))
        .style(theme::base())
        .wrap(Wrap { trim: false });
    let max = paragraph.line_count(body.width.max(1)).saturating_sub(1);
    frame.render_widget(paragraph.scroll((vm.scroll.min(max as u16), 0)), body);
    frame.render_widget(
        Paragraph::new(lines(&vm.footer))
            .style(theme::base())
            .wrap(Wrap { trim: false }),
        footer,
    );
}
