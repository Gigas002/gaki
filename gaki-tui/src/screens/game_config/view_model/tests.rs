use super::*;

#[test]
fn without_settings_every_row_says_what_applies() {
    assert_eq!(
        values(None),
        [
            "(none)",
            "(auto)",
            "(auto)",
            "(none)",
            "(none)",
            "(profile: off)"
        ]
        .map(String::from)
    );
}

#[test]
fn own_settings_win_over_the_profiles() {
    let mut env = std::collections::BTreeMap::new();
    env.insert("A".to_string(), "1".to_string());
    let cfg = GameSettings {
        profile: Some("p".into()),
        effective_profile: Some("q".into()),
        platform: Some("windows".into()),
        steam: Some("host".into()),
        args: vec!["-x".into(), "two words".into()],
        env,
        shader_cache: Some("/c".into()),
        ..Default::default()
    };
    let v = values(Some(&cfg));
    assert_eq!(v[0], "p");
    assert_eq!(v[1], "windows");
    assert_eq!(v[2], "host");
    assert_eq!(v[3], join_words(&cfg.args));
    assert_eq!(v[4], "A=1");
    assert_eq!(v[5], "/c");
}

#[test]
fn fallbacks_name_the_profile() {
    let mut effective_env = std::collections::BTreeMap::new();
    effective_env.insert("B".to_string(), "2".to_string());
    let cfg = GameSettings {
        effective_profile: Some("q".into()),
        effective_steam: "embedded".into(),
        effective_env,
        effective_shader_cache: Some("/s".into()),
        ..Default::default()
    };
    let v = values(Some(&cfg));
    assert_eq!(v[0], "(default: q)");
    assert_eq!(v[2], "(profile: embedded)");
    assert_eq!(v[4], "(profile: B)");
    assert_eq!(v[5], "(profile: /s)");
}

#[test]
fn the_highlighted_row_and_the_keys() {
    let browser = Browser::new(vec![]);
    let vm = build(&browser);
    assert_eq!(vm.title, "Game settings");
    assert_eq!(vm.lines[0][1].tone, Tone::Selection);
    assert_eq!(vm.lines[1][1], Seg::new("Platform: ", Tone::Label));
    assert_eq!(vm.lines[6][2], Seg::new("(none)", Tone::Value));
    assert!(vm.lines[9][0].text.contains("change"));
}
