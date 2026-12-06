use super::*;

fn branch(name: &str, description: &str, active: bool) -> Branch {
    Branch {
        name: name.into(),
        description: description.into(),
        active,
    }
}

#[test]
fn the_active_branch_is_marked_and_descriptions_follow() {
    let mut browser = Browser::new(vec![]);
    browser.branches = vec![
        branch("public", "", true),
        branch("beta", "Unstable", false),
    ];
    let vm = build(&browser);
    assert_eq!(
        vm.rows[0].rest,
        vec![Seg::new("  ", Tone::Plain), Seg::new("●", Tone::Good)]
    );
    assert_eq!(
        vm.rows[1].rest,
        vec![Seg::new("  ", Tone::Plain), Seg::new("Unstable", Tone::Dim)]
    );
    assert!(vm.rows[0].selected);
}

#[test]
fn none_says_so() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.empty, "No branches.");
    assert!(vm.title.starts_with("Branches (") && vm.title.contains("switch"));
}
