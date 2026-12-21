//! What the Settings overlay says: the tab bar, and the shown tab's lines and footer:
//! every `config.toml` key with its value (Settings), the profiles beside the
//! highlighted one's TOML or its editor (Profiles), `config check`'s findings (Check),
//! the running session daemons (Daemons), or what a clean would delete (Clean).

use gaki_core::core::utils::human_bytes;
use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use super::{
    CheckTab, CleanTab, DaemonsTab, Edit, ProfileField, ProfilesTab, SPECS, SettingsView, Tab,
};
use crate::app::browser::job::Load;
use crate::keymap::{OverlayAction as O, SettingsAction as S, hints, key_of, pair};

#[cfg(test)]
mod tests;

/// The overlay as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsVm {
    /// The tab bar, the shown tab selected, then the switch key.
    pub tabs: Vec<Seg>,
    /// The shown tab.
    pub body: Body,
}

/// The shown tab. Every footer sits at the bottom, wrapped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// Every key; the view shows the rows around `selected` that fit.
    Settings {
        /// A row per key.
        rows: Vec<Vec<Seg>>,
        /// The highlighted row.
        selected: usize,
        /// The keys' hints.
        footer: Vec<Vec<Seg>>,
    },
    /// The profiles, or `None` while they load.
    Profiles {
        /// The profiles.
        profiles: Option<Profiles>,
        /// The keys' hints.
        footer: Vec<Vec<Seg>>,
    },
    /// The findings, scrolled.
    Check {
        /// The findings.
        lines: Vec<Vec<Seg>>,
        /// The scroll, in rows.
        scroll: u16,
        /// The keys' hints.
        footer: Vec<Vec<Seg>>,
    },
    /// What a clean would delete.
    Clean {
        /// What would be deleted.
        lines: Vec<Vec<Seg>>,
        /// The keys' hints.
        footer: Vec<Vec<Seg>>,
    },
    /// The daemons, or `None` while the process list is read.
    Daemons {
        /// The daemons.
        daemons: Option<Daemons>,
        /// The keys' hints.
        footer: Vec<Vec<Seg>>,
    },
}

/// The Profiles tab once read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Profiles {
    /// Why the profiles couldn't be read.
    Failed(Vec<Seg>),
    /// The names on the left (the view shows those around `selected`), the detail on
    /// the right, scrolled.
    Ready {
        /// A line per profile.
        names: Vec<Vec<Seg>>,
        /// The highlighted one.
        selected: usize,
        /// The right side.
        detail: Detail,
        /// The right side's scroll, in rows.
        scroll: u16,
    },
}

/// The right side of the Profiles tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Detail {
    /// The highlighted profile's file, games, TOML and issues.
    Lines(Vec<Vec<Seg>>),
    /// The edited profile's fields.
    Editor(Editor),
}

/// The profile editor: a heading, the fields (long values wrap under the value
/// column at the view's width), and the profile's issues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Editor {
    /// The heading.
    pub head: Vec<Vec<Seg>>,
    /// The fields.
    pub fields: Vec<EditorField>,
    /// What is wrong with the profile.
    pub issues: Vec<Vec<Seg>>,
}

/// One field of the profile editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EditorField {
    /// The selection marker.
    pub marker: Seg,
    /// The label, padded to its column.
    pub label: Seg,
    /// The value, or what an unset field means.
    pub value: Seg,
}

/// The Daemons tab once the process list is read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Daemons {
    /// No daemon is running.
    Empty(Vec<Seg>),
    /// A column header, the rows (the view shows those around `selected`), and the
    /// highlighted daemon's command.
    Rows {
        /// The column header.
        header: Vec<Seg>,
        /// A row per daemon.
        rows: Vec<Vec<Seg>>,
        /// The highlighted row.
        selected: usize,
        /// The highlighted daemon's command, wrapped.
        command: Option<Vec<Vec<Seg>>>,
    },
}

/// The overlay.
pub fn build(view: &SettingsView) -> SettingsVm {
    let body = match view.tab {
        Tab::Settings => Body::Settings {
            rows: rows(view),
            selected: view.selected,
            footer: footer(view),
        },
        Tab::Profiles => Body::Profiles {
            profiles: view.profiles_tab.as_ref().map(profiles),
            footer: profiles_footer(view),
        },
        Tab::Check => Body::Check {
            lines: check_lines(view.check.as_ref()),
            scroll: view.check.as_ref().map_or(0, |c| c.scroll),
            footer: vec![dim(hints(&[
                (key_of(S::CheckAgain), "check again"),
                (pair(O::Down, O::Up), "scroll"),
                ("Esc".to_string(), "close"),
            ]))],
        },
        Tab::Daemons => Body::Daemons {
            daemons: view.daemons.as_ref().map(daemons),
            footer: daemons_footer(view, view.daemons.as_ref()),
        },
        Tab::Clean => Body::Clean {
            lines: clean_lines(view.clean.as_ref()),
            footer: clean_footer(view, view.clean.as_ref()),
        },
    };
    SettingsVm {
        tabs: tab_bar(view.tab),
        body,
    }
}

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn warn(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Warning)]
}

fn row_tone(selected: bool, other: Tone) -> Tone {
    if selected { Tone::Selection } else { other }
}

/// How `Enter` edits a key, for the description line.
fn how(edit: Edit) -> &'static str {
    match edit {
        Edit::Toggle { .. } => "Enter switches it",
        Edit::Choice { .. } | Edit::Profile => "Enter picks the next value",
        Edit::Library => "Enter picks the next library, e types a folder",
        Edit::Prompt => "Enter edits it",
    }
}

/// A row per key: the marker, the label, and the value being typed, the value, or the
/// default.
fn rows(view: &SettingsView) -> Vec<Vec<Seg>> {
    SPECS
        .iter()
        .enumerate()
        .map(|(i, spec)| {
            let selected = i == view.selected;
            let tone = row_tone(selected, Tone::Label);
            let editing = selected.then_some(view.input.as_ref()).flatten();
            let value = match (editing, view.value(i)) {
                (Some(text), _) => Seg::new(format!("{text}_"), Tone::Accent),
                (None, Some(value)) => Seg::new(value, Tone::Value),
                (None, None) => Seg::new(format!("({})", spec.default), Tone::Dim),
            };
            vec![
                Seg::new(selection_marker(selected), tone),
                Seg::new(format!("{:<30}", spec.label), tone),
                value,
            ]
        })
        .collect()
}

fn footer(view: &SettingsView) -> Vec<Vec<Seg>> {
    let spec = SPECS[view.selected.min(SPECS.len() - 1)];
    let mut lines = vec![dim(format!(
        "{} · default: {} · {}",
        spec.key,
        spec.default,
        how(spec.edit)
    ))];
    if let Some(pending) = &view.confirm {
        let question = SPECS[pending.index].confirm.unwrap_or("Save this change?");
        lines.push(warn(question));
        lines.push(dim("[y] yes  [n] no"));
        return lines;
    }
    if view.input.is_some() {
        lines.push(dim("Enter save · Esc cancel · empty unsets it"));
        return lines;
    }
    if let Some(e) = &view.error {
        lines.push(warn(format!("Couldn't read config.toml: {e}")));
    } else if !view.status.is_empty() {
        lines.push(vec![Seg::new(view.status.clone(), Tone::Accent)]);
    }
    lines.push(dim(hints(&[
        (pair(O::Down, O::Up), "move"),
        (key_of(S::Edit), "edit"),
        (key_of(S::Type), "type"),
        (key_of(S::Unset), "back to the default"),
        ("Esc".to_string(), "close"),
    ])));
    lines
}

fn tab_bar(current: Tab) -> Vec<Seg> {
    let mut segs = Vec::new();
    for tab in Tab::ALL {
        let label = format!(" {} ", tab.label());
        segs.push(Seg::new(
            label,
            if tab == current {
                Tone::Selection
            } else {
                Tone::Dim
            },
        ));
        segs.push(Seg::new(" ", Tone::Plain));
    }
    segs.push(Seg::new(
        hints(&[(key_of(O::NextTab), "switch")]),
        Tone::Dim,
    ));
    segs
}

fn status_and_hint(view: &SettingsView, hint: &str) -> Vec<Vec<Seg>> {
    let mut lines = Vec::new();
    if !view.status.is_empty() {
        lines.push(vec![Seg::new(view.status.clone(), Tone::Accent)]);
    }
    lines.push(dim(hint));
    lines
}

/// The Profiles tab's footer: the name prompt, the delete confirm, the editor's prompt
/// or hints, or the list's hints.
fn profiles_footer(view: &SettingsView) -> Vec<Vec<Seg>> {
    let tab = view.profiles_tab.as_ref();
    if let Some(name) = tab.and_then(|t| t.confirm_delete.as_ref()) {
        return vec![
            warn(format!("Delete the profile {name}? Its prefix stays.")),
            dim("[y] yes  [n] no"),
        ];
    }
    if let Some(name) = tab.and_then(|t| t.creating.as_ref()) {
        let mut lines = status_and_hint(view, "Enter create · Esc cancel");
        lines.insert(
            0,
            vec![
                Seg::new("New profile's name: ", Tone::Label),
                Seg::new(format!("{name}_"), Tone::Accent),
            ],
        );
        return lines;
    }
    if let Some(editor) = tab.and_then(|t| t.editor.as_ref()) {
        if let Some(input) = &editor.input {
            let mut lines = status_and_hint(
                view,
                "Enter save (empty removes it) · Esc cancel · quote words with spaces",
            );
            lines.insert(
                0,
                vec![
                    Seg::new(editor.field().prompt(), Tone::Label),
                    Seg::new(format!("{input}_"), Tone::Accent),
                ],
            );
            return lines;
        }
        return status_and_hint(
            view,
            &hints(&[
                (pair(O::Down, O::Up), "move"),
                (key_of(S::EditField), "change"),
                (key_of(S::UnsetField), "remove"),
                ("Esc".to_string(), "back"),
            ]),
        );
    }
    status_and_hint(
        view,
        &hints(&[
            (pair(O::Down, O::Up), "move"),
            (pair(O::PageUp, O::PageDown), "scroll"),
            (key_of(S::EditProfile), "edit"),
            (key_of(S::NewProfile), "new"),
            (key_of(S::DeleteProfile), "delete"),
            (key_of(S::MakeDefault), "make default"),
            ("Esc".to_string(), "close"),
        ]),
    )
}

fn profiles(tab: &ProfilesTab) -> Profiles {
    let data = match &tab.data {
        Err(e) => return Profiles::Failed(warn(format!("Couldn't read the profiles: {e}"))),
        Ok(data) => data,
    };
    let (names, selected) = if data.rows.is_empty() {
        (vec![dim(format!("No profiles in {}.", data.dir))], 0)
    } else {
        let names = data
            .rows
            .iter()
            .enumerate()
            .map(|(i, row)| {
                let selected = i == tab.selected;
                let tone = row_tone(selected, Tone::Value);
                let mut segs = vec![
                    Seg::new(selection_marker(selected), tone),
                    Seg::new(row.name.clone(), tone),
                ];
                if row.is_default {
                    segs.push(Seg::new("  default", Tone::Accent));
                }
                if !row.issues.is_empty() {
                    segs.push(Seg::new(" !", Tone::Warning));
                }
                segs
            })
            .collect();
        (names, tab.selected)
    };
    let detail = if tab.editor.is_some() {
        profile_editor(tab)
    } else {
        Detail::Lines(profile_detail(tab, &data.errors))
    };
    Profiles::Ready {
        names,
        selected,
        detail,
        scroll: tab.scroll,
    }
}

/// The editor's heading, fields and issues for the edited profile.
fn profile_editor(tab: &ProfilesTab) -> Detail {
    let (Some(editor), Some(row)) = (tab.editor.as_ref(), tab.edited()) else {
        return Detail::Lines(vec![dim("The profile is gone; Esc goes back.")]);
    };
    let head = vec![
        vec![Seg::new(format!("Editing {}", row.name), Tone::Label)],
        dim(row.path.clone()),
        Vec::new(),
    ];
    let fields = ProfileField::ALL
        .into_iter()
        .enumerate()
        .map(|(i, field)| {
            let selected = i == editor.field;
            let tone = row_tone(selected, Tone::Label);
            let value = match field.value(&row.profile) {
                Some(value) => Seg::new(value, Tone::Value),
                None => Seg::new(format!("({})", field.unset()), Tone::Dim),
            };
            EditorField {
                marker: Seg::new(selection_marker(selected), tone),
                label: Seg::new(format!("{:<15}", field.label()), tone),
                value,
            }
        })
        .collect();
    let mut issues = Vec::new();
    if !row.issues.is_empty() {
        issues.push(Vec::new());
        issues.extend(row.issues.iter().cloned().map(warn));
    }
    Detail::Editor(Editor {
        head,
        fields,
        issues,
    })
}

fn profile_detail(tab: &ProfilesTab, errors: &[String]) -> Vec<Vec<Seg>> {
    let mut lines = Vec::new();
    if let Some(row) = tab.selected_row() {
        lines.push(dim(row.path.clone()));
        lines.push(Vec::new());
        for issue in &row.issues {
            lines.push(warn(issue.clone()));
        }
        if !row.issues.is_empty() {
            lines.push(Vec::new());
        }
        lines.push(vec![Seg::new("Used by", Tone::Label)]);
        if row.games.is_empty() {
            lines.push(dim("  no game names it"));
        }
        for game in &row.games {
            lines.push(vec![Seg::new(format!("  {game}"), Tone::Value)]);
        }
        lines.push(Vec::new());
        for line in row.toml.lines() {
            lines.push(vec![Seg::new(line, Tone::Value)]);
        }
    }
    if !errors.is_empty() {
        lines.push(Vec::new());
        lines.push(vec![Seg::new("Profiles that didn't load", Tone::Label)]);
        for e in errors {
            lines.push(warn(e.clone()));
        }
    }
    lines
}

fn check_lines(check: Option<&CheckTab>) -> Vec<Vec<Seg>> {
    match check {
        None => vec![dim("Checking…")],
        Some(CheckTab {
            findings: Err(e), ..
        }) => vec![warn(format!("Couldn't check: {e}"))],
        Some(CheckTab {
            findings: Ok(findings),
            ..
        }) if findings.is_empty() => vec![vec![Seg::new("No problems found.", Tone::Good)]],
        Some(CheckTab {
            findings: Ok(findings),
            ..
        }) => findings
            .iter()
            .map(|f| {
                if f.error {
                    vec![Seg::new(f.text.clone(), Tone::ItemFailed)]
                } else {
                    warn(f.text.clone())
                }
            })
            .collect(),
    }
}

fn clean_footer(view: &SettingsView, tab: Option<&CleanTab>) -> Vec<Vec<Seg>> {
    if let Some(tab) = tab.filter(|t| t.confirm) {
        let total: u64 = tab
            .scan
            .ready()
            .map_or(0, |items| items.iter().map(|i| i.bytes).sum());
        return vec![
            warn(format!(
                "Delete all of this ({})? Caches fill again as gaki needs them.",
                human_bytes(total)
            )),
            dim("[y] yes  [n] no"),
        ];
    }
    let shaders = if tab.is_some_and(|t| t.all_shaders) {
        "only uninstalled games' shaders"
    } else {
        "every game's shaders"
    };
    status_and_hint(
        view,
        &hints(&[
            (key_of(S::Clean), "delete"),
            (key_of(S::AllShaders), shaders),
            (key_of(S::RescanClean), "scan again"),
            ("Esc".to_string(), "close"),
        ]),
    )
}

fn clean_lines(tab: Option<&CleanTab>) -> Vec<Vec<Seg>> {
    match tab.map(|t| &t.scan) {
        None | Some(Load::Loading(_)) => vec![dim("Looking for caches and leftovers…")],
        Some(Load::Failed(e)) => vec![warn(format!("Couldn't look: {e}"))],
        Some(Load::Ready(items)) if items.is_empty() => {
            vec![vec![Seg::new("Nothing to clean.", Tone::Good)]]
        }
        Some(Load::Ready(items)) => {
            let mut lines: Vec<Vec<Seg>> = gaki_app::clean::totals(items)
                .into_iter()
                .map(|(kind, (count, bytes))| {
                    vec![
                        Seg::new(format!("{:<10}", kind.as_str()), Tone::Label),
                        Seg::new(format!("{:>11}", human_bytes(bytes)), Tone::Value),
                        Seg::new(format!("  {count} item(s)"), Tone::Dim),
                    ]
                })
                .collect();
            let total: u64 = items.iter().map(|i| i.bytes).sum();
            lines.push(vec![
                Seg::new(format!("{:<10}", "total"), Tone::Label),
                Seg::new(format!("{:>11}", human_bytes(total)), Tone::Accent),
            ]);
            lines.push(Vec::new());
            lines.push(dim(
                "Never touched: config, session, installs, saves, prefixes, partial downloads.",
            ));
            lines
        }
    }
}

fn daemons_footer(view: &SettingsView, tab: Option<&DaemonsTab>) -> Vec<Vec<Seg>> {
    if let Some(confirm) = tab.and_then(|t| t.confirm.as_ref()) {
        let question = match confirm.pids.as_slice() {
            [pid] if !confirm.all => format!("Stop the daemon with PID {pid}?"),
            pids => format!("Stop all {} daemons?", pids.len()),
        };
        return vec![
            warn(format!(
                "{question} Its clients reconnect to a fresh one when they next need it."
            )),
            dim("[y] yes  [n] no"),
        ];
    }
    status_and_hint(
        view,
        &hints(&[
            (pair(O::Down, O::Up), "move"),
            (key_of(S::StopDaemon), "stop"),
            (key_of(S::StopAllDaemons), "stop all"),
            (key_of(S::RefreshDaemons), "refresh"),
            ("Esc".to_string(), "close"),
        ]),
    )
}

fn daemons(tab: &DaemonsTab) -> Daemons {
    if tab.rows.is_empty() {
        return Daemons::Empty(dim("No gaki-cli daemon is running."));
    }
    let rows = tab
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let selected = i == tab.selected;
            let tone = row_tone(selected, Tone::Value);
            vec![
                Seg::new(selection_marker(selected), tone),
                Seg::new(format!("{:<9}", row.pid), tone),
                Seg::new(
                    format!("{:<32}", row.config_dir.as_deref().unwrap_or("(default)")),
                    Tone::Value,
                ),
                Seg::new(
                    row.socket
                        .clone()
                        .unwrap_or_else(|| "(default)".to_string()),
                    Tone::Value,
                ),
            ]
        })
        .collect();
    Daemons::Rows {
        header: vec![Seg::new(
            format!("  {:<9}{:<32}{}", "PID", "CONFIG DIR", "SOCKET"),
            Tone::Label,
        )],
        rows,
        selected: tab.selected,
        command: tab.selected_row().map(|row| {
            vec![
                vec![Seg::new("Command", Tone::Label)],
                vec![Seg::new(row.command.clone(), Tone::Value)],
            ]
        }),
    }
}
