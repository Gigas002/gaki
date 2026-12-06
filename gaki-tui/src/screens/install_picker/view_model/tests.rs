use super::*;

fn library(path: &str, free: Option<u64>) -> LibraryFolder {
    LibraryFolder {
        path: path.into(),
        free_bytes: free,
        kind: "Steam layout",
        active: false,
        setting: String::new(),
    }
}

#[test]
fn a_library_without_room_is_flagged() {
    let mut browser = Browser::new(vec![]);
    browser.install_estimate = Some(100);
    browser.install_libraries = vec![library("/a", Some(100)), library("/b", Some(99))];
    let vm = build(&browser);
    assert_eq!(vm.lines[0][1], Seg::new(convert(100.0), Tone::Value));
    assert!(vm.lines[1].is_empty());
    assert_eq!(vm.lines[2].len(), 4, "fits: no warning");
    assert_eq!(vm.lines[2][3].tone, Tone::Dim);
    assert_eq!(vm.lines[3][3].tone, Tone::Warning);
    assert_eq!(
        vm.lines[3][4],
        Seg::new("  ✗ not enough space", Tone::Warning)
    );
}

#[test]
fn unknown_space_or_size_fits() {
    let mut browser = Browser::new(vec![]);
    browser.install_libraries = vec![library("/a", Some(1)), library("/b", None)];
    let vm = build(&browser);
    assert_eq!(vm.lines[0][0], Seg::new("▶ ", Tone::Selection));
    assert_eq!(vm.lines[0][3].tone, Tone::Dim);
    assert_eq!(vm.lines[1].len(), 3, "no free space shown");
}

#[test]
fn no_libraries_says_so() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(
        vm.lines,
        vec![vec![Seg::new("No library folders found.", Tone::Dim)]]
    );
    assert!(vm.title.starts_with("Install into which library?  ("));
}
