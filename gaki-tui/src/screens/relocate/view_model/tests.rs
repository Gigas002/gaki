use super::*;

#[test]
fn each_prompt_has_its_title_label_and_contents() {
    let mut browser = Browser::new(vec![]);
    browser.move_path = "/mnt".into();
    browser.move_status = "Moving".into();
    browser.import_path = "/lib".into();
    let m = build(&browser, Prompt::Move);
    assert_eq!(m.title, "Move install ([Enter] confirm, [Esc] cancel)");
    assert_eq!(m.label, "Destination library folder:");
    assert_eq!((m.value.as_str(), m.status.as_str()), ("/mnt", "Moving"));
    let r = build(&browser, Prompt::Relink);
    assert_eq!(r.title, "Relink install ([Enter] confirm, [Esc] cancel)");
    assert_eq!(r.label, "Destination library folder:");
    let i = build(&browser, Prompt::Import);
    assert_eq!(i.label, "Library folder with the existing files:");
    assert_eq!(i.value, "/lib");
}
