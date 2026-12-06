//! What the installs overlay says: the tabs in the title (the shown one bracketed with
//! a count), and the shown tab's rows and footer: the queue (running installs, then the
//! backlog), the duplicates (games in more than one library), or the transfer (export
//! the library, import one).

use gaki_app::install::InstallRow;
use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::list_panel::{Item, Props};
use gaki_tui_ui::tokens::Tone;

use super::transfer::{PlanLine, TransferTab, entry_label, plan_lines};
use super::{DuplicatesTab, InstallsTab, InstallsView, RowKind, row_kind};
use crate::app::browser::job::Load;
use crate::app::steam::DuplicateRow;
use crate::keymap::{self, InstallsAction as I, OverlayAction as O, hints, key_of, pair};
use crate::ui::date_time;
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn tone(selected: bool) -> Tone {
    if selected {
        Tone::Selection
    } else {
        Tone::Value
    }
}

/// `[Queue (2)] · Duplicates · Transfer`, the shown tab bracketed, with a count.
fn title(view: &InstallsView, count: Option<usize>) -> String {
    let mut title = String::new();
    for tab in InstallsTab::ALL {
        if !title.is_empty() {
            title.push_str(" · ");
        }
        if tab == view.tab {
            match count {
                Some(n) => title.push_str(&format!("[{} ({n})]", tab.label())),
                None => title.push_str(&format!("[{}]", tab.label())),
            }
        } else {
            title.push_str(tab.label());
        }
    }
    title
}

/// The overlay's shown tab.
pub fn build(view: &InstallsView) -> Props {
    match view.tab {
        InstallsTab::Duplicates => duplicates(view),
        InstallsTab::Transfer => transfer(view),
        InstallsTab::Queue => queue(view),
    }
}

fn queue(view: &InstallsView) -> Props {
    let (title, rows, selected) = match &view.rows {
        Err(e) => (
            title(view, None),
            vec![dim(format!("Couldn't read the install backlog: {e}")).into()],
            None,
        ),
        Ok(rows) if rows.is_empty() => (
            title(view, Some(0)),
            vec![dim("Nothing running, and the backlog is empty.").into()],
            None,
        ),
        Ok(rows) => (
            title(view, Some(rows.len())),
            rows.iter()
                .enumerate()
                .map(|(i, r)| row(r, i == view.selected).into())
                .collect(),
            Some(view.selected),
        ),
    };
    Props {
        title,
        rows,
        selected,
        footer: footer(view),
    }
}

/// `downloaded / total` and the percent, as far as they are known.
pub fn progress(row: &InstallRow) -> String {
    match (row.downloaded_bytes, row.total_bytes) {
        (_, 0) if row.downloaded_bytes == 0 => String::new(),
        (done, 0) => convert(done as f64),
        (done, total) => format!(
            "{} / {}  {}%",
            convert(done as f64),
            convert(total as f64),
            (done.min(total) * 100 / total)
        ),
    }
}

fn row(row: &InstallRow, selected: bool) -> Vec<Seg> {
    let name = if row.name.is_empty() {
        format!("app {}", row.app_id)
    } else {
        row.name.clone()
    };
    let state_tone = match row_kind(row) {
        RowKind::Running => Tone::Good,
        RowKind::Elsewhere => Tone::Accent,
        RowKind::Waiting => Tone::Warning,
    };
    let mut segs = vec![
        Seg::new(selection_marker(selected), tone(selected)),
        Seg::new(format!("{name:<28}"), tone(selected)),
        Seg::new(format!(" {:<18}", row.state), state_tone),
        Seg::new(progress(row), Tone::Dim),
    ];
    if !row.status.is_empty() {
        segs.push(Seg::new(format!("  {}", row.status), Tone::Dim));
    }
    segs
}

fn footer(view: &InstallsView) -> Vec<Vec<Seg>> {
    if let Some(confirm) = &view.confirm {
        let question = if confirm.delete_files {
            format!(
                "Forget {} and delete its partial files? This can't be undone.",
                confirm.name
            )
        } else {
            format!("Forget {}? Its files stay on disk.", confirm.name)
        };
        return vec![
            vec![Seg::new(question, Tone::Warning)],
            dim("[y] yes  [n] no"),
        ];
    }
    let mut lines = Vec::new();
    if !view.status.is_empty() {
        lines.push(vec![Seg::new(view.status.clone(), Tone::Warning)]);
    }
    lines.push(dim(hints(&[
        (keymap::get().label(I::Resume).replace(" / ", "/"), "resume"),
        (key_of(I::ResumeAll), "resume all"),
        (key_of(I::Pause), "pause"),
        (key_of(I::Stop), "stop"),
        (key_of(I::Forget), "forget"),
        (key_of(I::ForgetAndDelete), "forget + delete files"),
        (key_of(O::NextTab), "next tab"),
        ("Esc".to_string(), "close"),
    ])));
    lines
}

fn duplicate_row(row: &DuplicateRow, selected: bool) -> Item {
    let mut lines = vec![
        vec![
            Seg::new(selection_marker(selected), tone(selected)),
            Seg::new(row.name.clone(), tone(selected)),
            Seg::new(format!("  {}", row.app_id), Tone::Dim),
            Seg::new(
                format!("  {} reclaimable", convert(row.reclaimable() as f64)),
                Tone::Accent,
            ),
        ],
        vec![
            Seg::new("    keep   ", Tone::Good),
            Seg::new(row.keep.display().to_string(), Tone::Value),
            Seg::new(
                format!("  updated {}", date_time(row.keep_updated)),
                Tone::Dim,
            ),
        ],
    ];
    for stale in &row.stale {
        lines.push(vec![
            Seg::new("    stale  ", Tone::Warning),
            Seg::new(stale.path.display().to_string(), Tone::Value),
            Seg::new(
                format!(
                    "  {}  updated {}",
                    convert(stale.size as f64),
                    date_time(stale.last_updated)
                ),
                Tone::Dim,
            ),
        ]);
    }
    Item { lines }
}

fn duplicates(view: &InstallsView) -> Props {
    let tab: Option<&DuplicatesTab> = view.duplicates.as_ref();
    let hint = dim(hints(&[
        (pair(O::Down, O::Up), "move"),
        (key_of(I::Rescan), "scan again"),
        (key_of(O::NextTab), "next tab"),
        ("Esc".to_string(), "close"),
    ]));
    let (count, rows, selected, mut footer): (_, Vec<Item>, _, Vec<Vec<Seg>>) =
        match tab.map(|t| &t.scan) {
            None | Some(Load::Loading(_)) => (
                None,
                vec![dim("Scanning the Steam libraries…").into()],
                None,
                Vec::new(),
            ),
            Some(Load::Failed(e)) => (
                None,
                vec![dim(format!("Couldn't scan the Steam libraries: {e}")).into()],
                None,
                Vec::new(),
            ),
            Some(Load::Ready(rows)) if rows.is_empty() => (
                Some(0),
                vec![dim("No game is installed in more than one Steam library.").into()],
                None,
                Vec::new(),
            ),
            Some(Load::Ready(rows)) => {
                let selected = tab.map_or(0, |t| t.selected);
                let total: u64 = rows.iter().map(DuplicateRow::reclaimable).sum();
                (
                    Some(rows.len()),
                    rows.iter()
                        .enumerate()
                        .map(|(i, r)| duplicate_row(r, i == selected))
                        .collect(),
                    Some(selected),
                    vec![
                        vec![Seg::new(
                            format!(
                                "{} reclaimable. Two copies leave two manifests disagreeing, \
                                 so the game can report an update on every check.",
                                convert(total as f64)
                            ),
                            Tone::Warning,
                        )],
                        dim("gaki never deletes a copy: remove the stale folder yourself."),
                    ],
                )
            }
        };
    footer.push(hint);
    Props {
        title: title(view, count),
        rows,
        selected,
        footer,
    }
}

fn plan_row(line: PlanLine<'_>, selected: bool) -> Vec<Seg> {
    let (what, what_tone, entry) = match line {
        PlanLine::Install(e) => ("install", Tone::Good, e),
        PlanLine::Installed(e) => ("skip: installed", Tone::Dim, e),
        PlanLine::NotOwned(e) => ("skip: not owned", Tone::Warning, e),
    };
    let mut segs = vec![
        Seg::new(selection_marker(selected), tone(selected)),
        Seg::new(format!("{:<17}", what), what_tone),
        Seg::new(entry_label(entry), tone(selected)),
        Seg::new(format!("  {}", entry.app_id), Tone::Dim),
    ];
    if let PlanLine::Install(e) = line
        && let Some(branch) = &e.branch
    {
        segs.push(Seg::new(
            format!("  was on '{branch}'; installs take the default branch"),
            Tone::Dim,
        ));
    }
    segs
}

fn transfer_footer(tab: &TransferTab) -> Vec<Vec<Seg>> {
    let caret = if tab.editing { "▏" } else { "" };
    let scope = if tab.all {
        "every game in the library"
    } else {
        "installed games only"
    };
    let mut lines = vec![
        vec![
            Seg::new("File: ", Tone::Label),
            Seg::new(format!("{}{caret}", tab.path), Tone::Value),
        ],
        vec![
            Seg::new("Export: ", Tone::Label),
            Seg::new(scope, Tone::Value),
        ],
    ];
    if !tab.status.is_empty() {
        lines.push(vec![Seg::new(tab.status.clone(), Tone::Warning)]);
    }
    if tab.editing {
        lines.push(dim("Type the path  [Enter] done"));
    } else if let Some(plan) = tab.ready_plan().filter(|_| tab.confirm_open()) {
        let n = plan.install.len();
        let games = if n == 1 { "game" } else { "games" };
        lines.push(vec![Seg::new(
            format!("Install {n} {games} into the default library, one after another?"),
            Tone::Warning,
        )]);
        lines.push(dim("[y] yes  [n] no"));
    } else {
        lines.push(dim(hints(&[
            (key_of(I::EditPath), "edit path"),
            (key_of(I::ExportAll), "installed / all"),
            (key_of(I::Export), "export"),
            (key_of(I::Import), "import"),
            (key_of(O::NextTab), "next tab"),
            ("Esc".to_string(), "close"),
        ])));
    }
    lines
}

fn transfer(view: &InstallsView) -> Props {
    let tab = &view.transfer;
    let (count, rows, selected): (_, Vec<Item>, _) = match &tab.plan {
        None => (
            None,
            vec![
                dim(
                    "Export writes your library to a file; import reads one on another machine \
                     and installs the games that are missing.",
                )
                .into(),
            ],
            None,
        ),
        Some(Load::Loading(_)) => (
            None,
            vec![dim("Reading the file and your library…").into()],
            None,
        ),
        Some(Load::Failed(e)) => (None, vec![dim(format!("Import failed: {e}")).into()], None),
        Some(Load::Ready(plan)) => {
            let lines = plan_lines(plan);
            if lines.is_empty() {
                (Some(0), vec![dim("The file lists no games.").into()], None)
            } else {
                (
                    Some(lines.len()),
                    lines
                        .iter()
                        .enumerate()
                        .map(|(i, &l)| plan_row(l, i == tab.selected).into())
                        .collect(),
                    Some(tab.selected),
                )
            }
        }
    };
    Props {
        title: title(view, count),
        rows,
        selected,
        footer: transfer_footer(tab),
    }
}
