//! The Installs overlay (`X`): installs running in this TUI, then the
//! install backlog, which `gaki-cli` shares. Resume one or all (in turn),
//! pause, stop, and forget (optionally deleting the partial files). An
//! install another gaki process runs shows as "running elsewhere" and is
//! left to that process.
//!
//! A second tab (`Tab`) lists games installed in more than one Steam
//! library (`gaki-cli duplicates`): the copy kept, the stale ones with their
//! sizes, and the space deleting them would free. It is read-only; which
//! copy to delete is left to the user.
//!
//! A third tab, Transfer, exports the library to a file and imports one
//! (`gaki-cli library export`/`import`); see [`transfer`].
//!
//! ```text
//! ╭[Installs (2)] · Duplicates · Transfer────────────────────────╮
//! │▶ Portal 2                     running           4.29 GB / 8.5│
//! │  Hades                        interrupted         disk full  │
//! │                                                              │
//! │[r/Enter] resume  [R] resume all  [p] pause  [s] stop  [f] for│
//! ╰──────────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gaki_app::install::{InstallRow, RUNNING_ELSEWHERE, Signalled};

use ratatui::crossterm::event::KeyCode;

use crate::app::AppResult;
use crate::app::browser::Browser;
use crate::app::browser::job::Load;
use crate::app::client::Client;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};
use crate::utils::error::TuiError;

pub mod transfer;
pub use transfer::TransferTab;

/// How often the open overlay re-reads the list (local only).
const REFRESH: Duration = Duration::from_secs(1);

/// What a row is, for the keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// Running in this process.
    Running,
    /// Running in another gaki process.
    Elsewhere,
    /// A backlog entry (paused, interrupted, aborted, queued).
    Waiting,
}

/// What `row` is, by its state.
pub fn row_kind(row: &InstallRow) -> RowKind {
    match row.state {
        "running" => RowKind::Running,
        RUNNING_ELSEWHERE => RowKind::Elsewhere,
        _ => RowKind::Waiting,
    }
}

/// The overlay's tabs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum InstallsTab {
    /// The installs and the backlog.
    #[default]
    Queue,
    /// Games installed in more than one library.
    Duplicates,
    /// Export and import of the library list.
    Transfer,
}

impl InstallsTab {
    /// The tabs, in order.
    pub const ALL: [InstallsTab; 3] = [
        InstallsTab::Queue,
        InstallsTab::Duplicates,
        InstallsTab::Transfer,
    ];

    /// The tab's title.
    pub fn label(self) -> &'static str {
        match self {
            InstallsTab::Queue => "Installs",
            InstallsTab::Duplicates => "Duplicates",
            InstallsTab::Transfer => "Transfer",
        }
    }

    /// The tab after this one (`forward`) or before it, wrapping.
    pub fn step(self, forward: bool) -> InstallsTab {
        let n = Self::ALL.len();
        let i = Self::ALL.iter().position(|&t| t == self).unwrap_or(0);
        Self::ALL[if forward {
            (i + 1) % n
        } else {
            (i + n - 1) % n
        }]
    }
}

/// The Duplicates tab: the scan runs on a thread the first time it's shown.
pub struct DuplicatesTab {
    /// The scan: running, or what it found.
    pub scan: Load<Vec<steam::DuplicateRow>>,
    /// The highlighted row.
    pub selected: usize,
}

impl DuplicatesTab {
    /// A tab over `rows`, without scanning (tests, previews).
    pub fn with(rows: Vec<steam::DuplicateRow>) -> Self {
        Self {
            scan: Load::Ready(rows),
            selected: 0,
        }
    }

    fn start() -> Self {
        Self {
            scan: Load::start(steam::duplicates),
            selected: 0,
        }
    }

    /// The rows found; none while scanning.
    pub fn rows(&self) -> &[steam::DuplicateRow] {
        self.scan.ready().map(Vec::as_slice).unwrap_or_default()
    }
}

/// A forget waiting for its y/n.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ForgetConfirm {
    /// The app.
    pub app_id: u32,
    /// Its name.
    pub name: String,
    /// Delete the partial files too.
    pub delete_files: bool,
}

/// The Installs overlay's state.
pub struct InstallsView {
    /// The rows, or why they couldn't be read.
    pub rows: Result<Vec<InstallRow>, String>,
    /// The highlighted row.
    pub selected: usize,
    /// The forget waiting for its y/n.
    pub confirm: Option<ForgetConfirm>,
    /// A one-line message (an action's result).
    pub status: String,
    /// The tab shown.
    pub tab: InstallsTab,
    /// The Duplicates tab, once shown.
    pub duplicates: Option<DuplicatesTab>,
    /// The Transfer tab.
    pub transfer: TransferTab,
    /// When the list was last read; `None` until the first poll stamps it.
    refreshed: Option<Instant>,
}

impl InstallsView {
    /// A view over `rows`, without reading anything (tests, previews).
    pub fn with_rows(rows: Vec<InstallRow>) -> Self {
        Self {
            rows: Ok(rows),
            selected: 0,
            confirm: None,
            status: String::new(),
            tab: InstallsTab::Queue,
            duplicates: None,
            transfer: TransferTab::default(),
            refreshed: None,
        }
    }

    fn load(now: Instant) -> Self {
        let mut view = Self::with_rows(Vec::new());
        view.refresh(now);
        view
    }

    /// Re-read the list at `now`, keeping the highlight on the same app if it's
    /// still there.
    pub fn refresh(&mut self, now: Instant) {
        let keep = self.selected_row().map(|r| r.app_id);
        self.set_rows(steam::install_rows().map_err(|e| e.to_string()));
        self.refreshed = Some(now);
        if let Some(app_id) = keep
            && let Ok(rows) = &self.rows
            && let Some(i) = rows.iter().position(|r| r.app_id == app_id)
        {
            self.selected = i;
        }
    }

    pub(crate) fn set_rows(&mut self, rows: Result<Vec<InstallRow>, String>) {
        self.rows = rows;
        let len = self.rows.as_ref().map_or(0, Vec::len);
        self.selected = self.selected.min(len.saturating_sub(1));
    }

    /// The highlighted row.
    pub fn selected_row(&self) -> Option<&InstallRow> {
        self.rows.as_ref().ok()?.get(self.selected)
    }

    fn row_name(row: &InstallRow) -> String {
        if row.name.is_empty() {
            format!("app {}", row.app_id)
        } else {
            row.name.clone()
        }
    }
}

const ELSEWHERE_HINT: &str = "Another gaki process is running it; stop it there.";

impl Browser {
    /// Open the Installs overlay.
    pub fn open_installs(&mut self) {
        self.installs = Some(InstallsView::load(self.clock.now()));
    }

    /// Close the Installs overlay.
    pub fn close_installs(&mut self) {
        self.installs = None;
    }

    /// Switch to the next tab (`forward`) or the previous one. The
    /// duplicates scan runs the first time Duplicates is shown; `r` there
    /// rescans.
    pub fn installs_tab(&mut self, forward: bool) {
        if let Some(view) = &mut self.installs {
            view.tab = view.tab.step(forward);
            if view.tab == InstallsTab::Duplicates && view.duplicates.is_none() {
                view.duplicates = Some(DuplicatesTab::start());
            }
        }
    }

    /// `r` in the Duplicates tab: scan again.
    pub fn rescan_duplicates(&mut self) {
        if let Some(view) = &mut self.installs
            && !view
                .duplicates
                .as_ref()
                .is_some_and(|d| d.scan.is_loading())
        {
            view.duplicates = Some(DuplicatesTab::start());
        }
    }

    /// Move the shown tab's highlight by `delta` rows.
    pub fn installs_move(&mut self, delta: isize) {
        if self
            .installs
            .as_ref()
            .is_some_and(|v| v.tab == InstallsTab::Transfer)
        {
            self.transfer_move(delta);
            return;
        }
        if let Some(view) = &mut self.installs
            && view.tab == InstallsTab::Duplicates
        {
            if let Some(tab) = &mut view.duplicates {
                let len = tab.rows().len();
                tab.selected = tab
                    .selected
                    .saturating_add_signed(delta)
                    .min(len.saturating_sub(1));
            }
            return;
        }
        if let Some(view) = &mut self.installs {
            let len = view.rows.as_ref().map_or(0, Vec::len);
            view.selected = view
                .selected
                .saturating_add_signed(delta)
                .min(len.saturating_sub(1));
        }
    }

    /// Resume the highlighted entry (`Enter`/`r`), or every waiting one in
    /// turn (`R`), each into the library and platform it was started with.
    pub fn installs_resume(&mut self, client: &Client, all: bool) -> Result<(), TuiError> {
        let Some(view) = &self.installs else {
            return Ok(());
        };
        let targets: Vec<(u32, String, Option<String>)> = match &view.rows {
            Ok(rows) if all => rows
                .iter()
                .filter(|r| row_kind(r) == RowKind::Waiting)
                .map(|r| {
                    (
                        r.app_id,
                        InstallsView::row_name(r),
                        r.entry.as_ref().map(|e| e.library.clone()),
                    )
                })
                .collect(),
            _ => {
                let Some(row) = view.selected_row() else {
                    return Ok(());
                };
                let message = match row_kind(row) {
                    RowKind::Running => Some("It is already running."),
                    RowKind::Elsewhere => Some(ELSEWHERE_HINT),
                    RowKind::Waiting => None,
                };
                if let Some(message) = message {
                    self.set_installs_status(message.to_string());
                    return Ok(());
                }
                vec![(
                    row.app_id,
                    InstallsView::row_name(row),
                    row.entry.as_ref().map(|e| e.library.clone()),
                )]
            }
        };
        if targets.is_empty() {
            self.set_installs_status("Nothing to resume.".to_string());
            return Ok(());
        }
        let mut jobs = Vec::with_capacity(targets.len());
        for (app_id, _, library) in &targets {
            let id = *app_id as i32;
            let status = self
                .items
                .iter()
                .find(|g| g.id == id)
                .map(|g| g.status_counter())
                .unwrap_or_else(|| Arc::new(Mutex::new(None)));
            let library = library.clone().filter(|l| !l.is_empty());
            let control = self.begin_install(id, library);
            jobs.push(steam::ResumeJob {
                app_id: id,
                status,
                control,
            });
        }
        client.resume(jobs)?;
        let message = match targets.as_slice() {
            [(_, name, _)] => format!("Resuming {name}…"),
            many => format!("Resuming {} installs, one after another…", many.len()),
        };
        self.set_installs_status(message);
        Ok(())
    }

    /// Pause (`p`) or stop (`s`) the highlighted install. One this TUI
    /// tracks goes through its control (so the library badge follows); a
    /// backlog entry is relabelled; another process's is refused.
    pub fn installs_signal(&mut self, pause: bool) {
        let Some(row) = self.installs.as_ref().and_then(InstallsView::selected_row) else {
            return;
        };
        let (app_id, name, kind) = (row.app_id, InstallsView::row_name(row), row_kind(row));
        let id = app_id as i32;
        if kind == RowKind::Running && self.install_controls.contains_key(&id) {
            if pause {
                self.pause_install(id);
            } else {
                self.stop_install(id);
            }
            self.set_installs_status(format!(
                "{} {name}…",
                if pause { "Pausing" } else { "Stopping" }
            ));
            return;
        }
        let message = match steam::install_signal(app_id, pause) {
            Ok(Signalled::Running) => {
                format!("{} {name}…", if pause { "Pausing" } else { "Stopping" })
            }
            Ok(Signalled::Elsewhere) => ELSEWHERE_HINT.to_string(),
            Ok(Signalled::Relabelled(state)) => {
                format!("{name} is not downloading; marked {}.", state.as_str())
            }
            Ok(Signalled::NotFound) => format!("{name} is no longer in the list."),
            Err(e) => e.to_string(),
        };
        self.set_installs_status(message);
        self.refresh_installs();
    }

    /// Ask to forget the highlighted entry (`f`), or to forget it and delete
    /// its partial files (`F`). Running installs are refused.
    pub fn begin_installs_forget(&mut self, delete_files: bool) {
        let Some(view) = &mut self.installs else {
            return;
        };
        let Some(row) = view.selected_row() else {
            return;
        };
        match row_kind(row) {
            RowKind::Running => view.status = "Stop it first.".to_string(),
            RowKind::Elsewhere => view.status = ELSEWHERE_HINT.to_string(),
            RowKind::Waiting => {
                view.confirm = Some(ForgetConfirm {
                    app_id: row.app_id,
                    name: InstallsView::row_name(row),
                    delete_files,
                });
            }
        }
    }

    /// Whether a forget waits for its y/n.
    pub fn installs_confirm_open(&self) -> bool {
        self.installs.as_ref().is_some_and(|v| v.confirm.is_some())
    }

    /// Answer the forget confirm.
    pub fn answer_installs_confirm(&mut self, yes: bool) {
        let Some(confirm) = self.installs.as_mut().and_then(|v| v.confirm.take()) else {
            return;
        };
        if !yes {
            return;
        }
        let message = match steam::install_forget(confirm.app_id, confirm.delete_files) {
            Ok(Some(dir)) => format!("Forgot {} and deleted {}.", confirm.name, dir.display()),
            Ok(None) => format!("Forgot {}.", confirm.name),
            Err(e) => e.to_string(),
        };
        self.set_installs_status(message);
        self.refresh_installs();
    }

    fn set_installs_status(&mut self, message: String) {
        if let Some(view) = &mut self.installs {
            view.status = message;
        }
    }

    fn refresh_installs(&mut self) {
        let now = self.clock.now();
        if let Some(view) = &mut self.installs {
            view.refresh(now);
        }
    }

    /// Re-read the list once a second while the overlay is open, for live
    /// progress and for installs other processes start or finish.
    pub fn poll_installs(&mut self) {
        let now = self.clock.now();
        if let Some(view) = &mut self.installs {
            if let Some(tab) = &mut view.duplicates {
                tab.scan.poll();
            }
            view.transfer.poll();
            if refresh_due(&mut view.refreshed, now) {
                view.refresh(now);
            }
        }
    }
}

/// Whether the list read at `refreshed` is due again at `now`: a second after it was
/// read. A view not read yet is stamped at its first poll, not read then.
fn refresh_due(refreshed: &mut Option<Instant>, now: Instant) -> bool {
    match *refreshed {
        None => {
            *refreshed = Some(now);
            false
        }
        Some(at) => now.saturating_duration_since(at) >= REFRESH,
    }
}

#[cfg(test)]
mod tests;

/// Keys in the installs overlay: the forget question, the transfer path and the import
/// question take their own keys; otherwise the shown tab's actions, tabs, move, close.
pub(crate) fn key(browser: &mut Browser, client: &Client, key: Key) -> AppResult {
    let input = key.code;
    if browser.installs_confirm_open() {
        match input {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                browser.answer_installs_confirm(true)
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                browser.answer_installs_confirm(false)
            }
            _ => {}
        }
        return Ok(());
    }
    if browser.transfer_editing() {
        match input {
            KeyCode::Enter | KeyCode::Esc => browser.transfer_path_done(),
            KeyCode::Backspace => browser.transfer_path_pop(),
            KeyCode::Char(c) => browser.transfer_path_push(c),
            _ => {}
        }
        return Ok(());
    }
    if browser.transfer_confirm_open() {
        match input {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => {
                browser.answer_transfer_confirm(client, true)?
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                browser.answer_transfer_confirm(client, false)?
            }
            _ => match common(key) {
                Some(O::Down) => browser.installs_move(1),
                Some(O::Up) => browser.installs_move(-1),
                Some(O::PageDown) => browser.installs_move(10),
                Some(O::PageUp) => browser.installs_move(-10),
                _ => {}
            },
        }
        return Ok(());
    }
    use crate::keymap::InstallsAction as I;
    let group = match browser.installs.as_ref().map(|v| v.tab) {
        Some(InstallsTab::Duplicates) => "duplicates",
        Some(InstallsTab::Transfer) => "transfer",
        _ => "queue",
    };
    match own::<I>(key, Some(group)) {
        _ if input == KeyCode::Esc => browser.close_installs(),
        Some(I::Resume) => browser.installs_resume(client, false)?,
        Some(I::ResumeAll) => browser.installs_resume(client, true)?,
        Some(I::Pause) => browser.installs_signal(true),
        Some(I::Stop) => browser.installs_signal(false),
        Some(I::Forget) => browser.begin_installs_forget(false),
        Some(I::ForgetAndDelete) => browser.begin_installs_forget(true),
        Some(I::Rescan) => browser.rescan_duplicates(),
        Some(I::EditPath) => browser.transfer_edit_path(),
        Some(I::ExportAll) => browser.transfer_toggle_all(),
        Some(I::Export) => browser.transfer_export(),
        Some(I::Import) => browser.transfer_import(),
        None => match common(key) {
            Some(O::Close) => browser.close_installs(),
            Some(O::NextTab) => browser.installs_tab(true),
            Some(O::PreviousTab) => browser.installs_tab(false),
            Some(O::Down) => browser.installs_move(1),
            Some(O::Up) => browser.installs_move(-1),
            Some(O::PageDown) => browser.installs_move(10),
            Some(O::PageUp) => browser.installs_move(-10),
            None => {}
        },
    }
    Ok(())
}
