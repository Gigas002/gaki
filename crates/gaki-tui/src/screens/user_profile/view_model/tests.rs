use super::*;

fn profile() -> UserProfile {
    UserProfile {
        steam_id: 7,
        persona_name: Some("Ferris".into()),
        profile_url: "https://example.com/f".into(),
        game_app_id: Some(10),
        summary: Some("a<br>b".into()),
        ban_expires: Some(0),
        ..UserProfile::default()
    }
}

#[test]
fn a_loaded_profile_names_the_title_and_lists_its_fields() {
    let vm = build(&ProfileView::with_profile(profile()));
    assert_eq!(vm.title, "Profile · Ferris");
    assert_eq!(vm.body[0][0], Seg::new("Ferris", Tone::Accent));
    assert_eq!(vm.body[2], field("Profile", "https://example.com/f"));
    assert!(vm.body.contains(&field("Playing", "app 10")));
    let n = vm.body.len();
    assert_eq!(
        vm.body[n - 1],
        warn(format!("Community ban until {}", date(0)))
    );
    assert!(vm.footer[0][0].text.contains("profile page"));
}

#[test]
fn a_label_pads_to_eleven_columns() {
    assert_eq!(field("Name", "x")[0].text, "Name       ");
}

#[test]
fn before_and_during_a_lookup() {
    let mut view = ProfileView::default();
    assert_eq!(build(&view).body, vec![dim("Type who to look up.")]);
    assert_eq!(build(&view).title, "Profile");
    assert!(!build(&view).footer[0][0].text.contains("profile page"));
    view.input = Some("me".into());
    let vm = build(&view);
    assert_eq!(vm.footer[0][1], Seg::new("me", Tone::Accent));
    assert_eq!(vm.footer.len(), 2);
}
