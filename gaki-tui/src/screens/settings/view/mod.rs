//! Draws the Settings overlay: the tab bar, then the shown tab over its wrapped footer
//! (at most half the body). Lists show the rows around their selection that fit; the
//! profile editor wraps long values under the value column; the Check and Profiles
//! details scroll.

use gaki_tui_ui::atoms::text::{Seg, line};
use gaki_tui_ui::tokens::Tone;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::view_model::{Body, Daemons, Detail, Editor, Profiles, SettingsVm};
use crate::ui::theme;

#[cfg(test)]
mod tests;

fn lines(rows: &[Vec<Seg>]) -> Vec<Line<'static>> {
    rows.iter().map(|segs| line(theme::get(), segs)).collect()
}

/// The rows of `rows` that fit in `height`, keeping `selected` in view.
pub fn window(rows: &[Vec<Seg>], selected: usize, height: usize) -> &[Vec<Seg>] {
    let height = height.max(1);
    let skip = selected.saturating_sub(height - 1).min(rows.len());
    let end = (skip + height).min(rows.len());
    &rows[skip..end]
}

/// A wrapped footer at the bottom of `area`, at most half its height; returns the area
/// left above it.
fn with_footer(frame: &mut Frame, area: Rect, footer: &[Vec<Seg>]) -> Rect {
    let footer = Paragraph::new(lines(footer))
        .style(theme::base())
        .wrap(Wrap { trim: false });
    let height = (footer.line_count(area.width.max(1)) as u16).min(area.height / 2);
    let [body, _, bottom] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(height),
    ])
    .areas(area);
    frame.render_widget(footer, bottom);
    body
}

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &SettingsVm) {
    let block = theme::panel("Settings".to_string());
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new("").block(block).style(theme::base()), area);
    let [bar, _, body] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(line(theme::get(), &vm.tabs)).style(theme::base()),
        bar,
    );
    match &vm.body {
        Body::Settings {
            rows,
            selected,
            footer,
        } => {
            let list = with_footer(frame, body, footer);
            frame.render_widget(
                Paragraph::new(lines(window(rows, *selected, list.height as usize)))
                    .style(theme::base()),
                list,
            );
        }
        Body::Profiles { profiles, footer } => {
            let area = with_footer(frame, body, footer);
            draw_profiles(frame, area, profiles.as_ref());
        }
        Body::Check {
            lines: rows,
            scroll,
            footer,
        } => {
            let area = with_footer(frame, body, footer);
            let paragraph = Paragraph::new(lines(rows))
                .style(theme::base())
                .wrap(Wrap { trim: false });
            let max = paragraph.line_count(area.width.max(1)).saturating_sub(1);
            frame.render_widget(paragraph.scroll(((*scroll).min(max as u16), 0)), area);
        }
        Body::Clean {
            lines: rows,
            footer,
        } => {
            let area = with_footer(frame, body, footer);
            frame.render_widget(
                Paragraph::new(lines(rows))
                    .style(theme::base())
                    .wrap(Wrap { trim: false }),
                area,
            );
        }
        Body::Daemons { daemons, footer } => {
            let area = with_footer(frame, body, footer);
            draw_daemons(frame, area, daemons.as_ref());
        }
    }
}

fn draw_profiles(frame: &mut Frame, body: Rect, profiles: Option<&Profiles>) {
    let (names, selected, detail, scroll) = match profiles {
        None => {
            let loading = vec![Seg::new("Loading…", Tone::Dim)];
            frame.render_widget(Paragraph::new(line(theme::get(), &loading)), body);
            return;
        }
        Some(Profiles::Failed(why)) => {
            frame.render_widget(
                Paragraph::new(line(theme::get(), why)).wrap(Wrap { trim: false }),
                body,
            );
            return;
        }
        Some(Profiles::Ready {
            names,
            selected,
            detail,
            scroll,
        }) => (names, *selected, detail, *scroll),
    };
    let [list, detail_area] =
        Layout::horizontal([Constraint::Percentage(30), Constraint::Percentage(70)]).areas(body);
    frame.render_widget(
        Paragraph::new(lines(window(names, selected, list.height as usize))).style(theme::base()),
        list,
    );
    let rows = match detail {
        Detail::Lines(rows) => rows.clone(),
        Detail::Editor(editor) => editor_rows(editor, usize::from(detail_area.width)),
    };
    let paragraph = Paragraph::new(lines(&rows))
        .style(theme::base())
        .wrap(Wrap { trim: false });
    let max = paragraph
        .line_count(detail_area.width.max(1))
        .saturating_sub(1);
    frame.render_widget(paragraph.scroll((scroll.min(max as u16), 0)), detail_area);
}

/// The editor's rows at `width` columns: a long value wraps under the value column,
/// not under the labels.
pub fn editor_rows(editor: &Editor, width: usize) -> Vec<Vec<Seg>> {
    let mut rows = editor.head.clone();
    for field in &editor.fields {
        let indent = field.marker.text.chars().count() + field.label.text.chars().count();
        let mut parts =
            gaki_tui_ui::atoms::text::wrap(&field.value.text, width.saturating_sub(indent))
                .into_iter();
        rows.push(vec![
            field.marker.clone(),
            field.label.clone(),
            Seg::new(parts.next().unwrap_or_default(), field.value.tone),
        ]);
        for part in parts {
            rows.push(vec![
                Seg::new(" ".repeat(indent), Tone::Plain),
                Seg::new(part, field.value.tone),
            ]);
        }
    }
    rows.extend(editor.issues.iter().cloned());
    rows
}

fn draw_daemons(frame: &mut Frame, body: Rect, daemons: Option<&Daemons>) {
    let (header, rows, selected, command) = match daemons {
        None => {
            let reading = vec![Seg::new("Reading the process list…", Tone::Dim)];
            frame.render_widget(Paragraph::new(line(theme::get(), &reading)), body);
            return;
        }
        Some(Daemons::Empty(why)) => {
            frame.render_widget(
                Paragraph::new(line(theme::get(), why)).style(theme::base()),
                body,
            );
            return;
        }
        Some(Daemons::Rows {
            header,
            rows,
            selected,
            command,
        }) => (header, rows, *selected, command),
    };
    let [list, _, detail] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(5),
    ])
    .areas(body);
    let height = (list.height as usize).saturating_sub(1).max(1);
    let mut shown = vec![header.clone()];
    shown.extend(window(rows, selected, height).iter().cloned());
    frame.render_widget(Paragraph::new(lines(&shown)).style(theme::base()), list);
    if let Some(command) = command {
        frame.render_widget(
            Paragraph::new(lines(command))
                .style(theme::base())
                .wrap(Wrap { trim: false }),
            detail,
        );
    }
}
