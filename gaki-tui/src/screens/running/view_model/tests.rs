use super::*;
use crate::app::steam::RunningGame;

fn game(name: &str, pid: u32) -> RunningGame {
    RunningGame {
        app_id: 1,
        name: name.into(),
        pid,
    }
}

#[test]
fn the_title_names_the_stop_key() {
    let vm = build(&Browser::new(vec![]));
    assert_eq!(
        vm.title,
        format!(
            "Running ({})",
            hints(&[(key_of(RunningAction::Stop), "stop")])
        )
    );
    assert!(vm.rows.is_empty());
    assert_eq!(vm.empty, "No games running.");
}

#[test]
fn rows_carry_the_pid_and_the_highlight() {
    let mut browser = Browser::new(vec![]);
    browser.running = vec![game("A", 10), game("B", 20)];
    browser.running_index = 1;
    let vm = build(&browser);
    assert_eq!(
        vm.rows,
        vec![
            Row {
                name: "A".into(),
                pid: "pid 10".into(),
                selected: false
            },
            Row {
                name: "B".into(),
                pid: "pid 20".into(),
                selected: true
            },
        ]
    );
}
