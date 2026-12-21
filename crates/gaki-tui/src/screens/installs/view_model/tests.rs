use super::*;

fn install_row(name: &str, downloaded: u64, total: u64) -> InstallRow {
    InstallRow {
        app_id: 7,
        name: name.into(),
        downloaded_bytes: downloaded,
        total_bytes: total,
        status: String::new(),
        is_downloading: false,
        state: "queued",
        entry: None,
    }
}

#[test]
fn progress_shows_what_is_known() {
    assert_eq!(progress(&install_row("a", 0, 0)), "");
    assert_eq!(progress(&install_row("a", 512, 0)), convert(512.0));
    assert_eq!(
        progress(&install_row("a", 50, 200)),
        format!("{} / {}  25%", convert(50.0), convert(200.0))
    );
    // More than the total (a resumed count) stays at 100%.
    assert!(progress(&install_row("a", 300, 200)).ends_with("100%"));
}

#[test]
fn the_title_brackets_the_shown_tab_with_its_count() {
    let view = InstallsView::with_rows(vec![install_row("", 0, 0)]);
    let vm = build(&view);
    assert!(
        vm.title
            .starts_with(&format!("[{} (1)]", InstallsTab::Queue.label()))
    );
    // A row without a name is named by its app id.
    assert_eq!(vm.rows[0].lines[0][1].text, format!("{:<28}", "app 7"));
}

#[test]
fn an_empty_queue_says_so() {
    let vm = build(&InstallsView::with_rows(vec![]));
    assert_eq!(
        vm.rows,
        vec![Item::from(dim(
            "Nothing running, and the backlog is empty."
        ))]
    );
    assert_eq!(vm.selected, None);
}
