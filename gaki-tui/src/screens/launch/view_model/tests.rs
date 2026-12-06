use super::*;

fn option(description: &str, executable: &str, arguments: &str) -> LaunchOption {
    LaunchOption {
        description: description.into(),
        executable: executable.into(),
        arguments: arguments.into(),
        ..Default::default()
    }
}

#[test]
fn none_says_so_dimmed() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(vm.title, "Launch options (0)");
    assert_eq!(
        vm.lines,
        vec![vec![Seg::new("No launch options.", Tone::Dim)]]
    );
}

#[test]
fn a_named_option_shows_its_whole_command() {
    let mut browser = Browser::new(vec![]);
    browser.launch_options = vec![option("Play", "game.exe", "-dx11")];
    let o = &browser.launch_options[0];
    let vm = build(&browser);
    assert_eq!(vm.lines[0][0], Seg::new(o.display_name(), Tone::Value));
    assert_eq!(
        vm.lines[0][1],
        Seg::new(format!("  {}", o.command()), Tone::Dim)
    );
    assert_eq!(
        vm.lines[0][2],
        Seg::new(format!("  [{}]", o.os_tag()), Tone::Accent)
    );
}

#[test]
fn an_option_named_by_its_executable_shows_only_the_arguments() {
    let mut browser = Browser::new(vec![]);
    browser.launch_options = vec![option("", "game.exe", " -x ")];
    let o = &browser.launch_options[0];
    assert_eq!(o.display_name(), o.executable, "the fixture's premise");
    assert_eq!(build(&browser).lines[0][1], Seg::new("  -x", Tone::Dim));
}
