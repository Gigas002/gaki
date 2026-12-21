use super::*;
use crate::app::steam::{CloudConflict, CloudFile};

#[test]
fn files_become_rows_and_none_says_so() {
    let mut browser = Browser::new(vec![]);
    assert_eq!(build(&browser).empty.as_deref(), Some("No cloud files."));
    browser.cloud_files = vec![CloudFile {
        filename: "save.dat".into(),
        size: 2048,
        timestamp: 0,
    }];
    let vm = build(&browser);
    assert_eq!(vm.empty, None);
    assert_eq!(
        vm.files,
        vec![FileRow {
            name: "save.dat".into(),
            size: convert(2048.0),
            modified: String::new()
        }]
    );
}

#[test]
fn conflicts_mark_the_newer_side_and_ask_before_resolving() {
    let mut browser = Browser::new(vec![]);
    browser.cloud_status = "Synced.".into();
    browser.cloud_state.conflicts = vec![CloudConflict {
        filename: "a".into(),
        local_size: 1,
        local_timestamp: 20,
        cloud_size: 1,
        cloud_timestamp: 10,
    }];
    let vm = build(&browser);
    assert_eq!(vm.header[0], vec![Seg::new("Synced.", Tone::Accent)]);
    assert_eq!(vm.header[2], vec![Seg::new("  a", Tone::Warning)]);
    assert_eq!(vm.header[3][0].tone, Tone::Good);
    assert!(vm.header[3][0].text.ends_with("UTC  newer"));
    assert_eq!(vm.header[4][0].tone, Tone::Dim);
    assert!(vm.header[5][0].text.contains("keep the cloud copies"));
    browser.cloud_state.confirm = Some(CloudResolve::KeepLocal);
    let vm = build(&browser);
    assert!(
        vm.header[5][0]
            .text
            .starts_with("Overwrite the cloud copies")
    );
}
