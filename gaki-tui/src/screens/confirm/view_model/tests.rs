use super::*;

#[cfg(feature = "install")]
#[test]
fn the_questions_name_what_they_are_about() {
    assert_eq!(install("Portal"), "Portal is not installed. Install now?");
    assert_eq!(uninstall("Portal"), "Uninstall Portal?");
}

#[cfg(feature = "social")]
#[test]
fn removing_a_friend_names_them() {
    assert_eq!(remove_friend("Ferris"), "Remove Ferris?");
}
