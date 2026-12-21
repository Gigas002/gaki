use super::*;
use std::sync::Mutex;

/// Everything a recording relay was sent, in order.
type Recorded = Arc<Mutex<Vec<(RelayStream, Vec<u8>)>>>;

/// A relay recording everything sent to it.
fn recording_relay(verbosity: u8) -> (Relay, Recorded) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink_seen = Arc::clone(&seen);
    let relay = Relay::new(
        verbosity,
        Arc::new(move |stream, bytes: &[u8]| {
            sink_seen.lock().unwrap().push((stream, bytes.to_vec()))
        }),
    );
    (relay, seen)
}

fn echo_command() -> std::process::Command {
    let mut cmd = std::process::Command::new("sh");
    cmd.args(["-c", "echo out; echo err >&2"]);
    cmd
}

fn collected(seen: &Mutex<Vec<(RelayStream, Vec<u8>)>>, stream: RelayStream) -> String {
    let bytes: Vec<u8> = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|(s, _)| *s == stream)
        .flat_map(|(_, b)| b.clone())
        .collect();
    String::from_utf8_lossy(&bytes).trim().to_string()
}

/// Wait until every pump has hit EOF. Each pump holds a clone of the relay, whose sink
/// holds the other reference to `seen`; when the last pump ends, only the test's is left.
fn pumps_done(seen: &Recorded) {
    while Arc::strong_count(seen) > 1 {
        std::thread::yield_now();
    }
}

#[tokio::test]
async fn child_output_is_relayed_inside_a_scope() {
    let (relay, seen) = recording_relay(1);
    let mut child = scoped(relay, async {
        let mut cmd = echo_command();
        cmd.stdout(child_stdio()).stderr(child_stdio());
        cmd.spawn().map(attach).unwrap()
    })
    .await;
    child.wait().unwrap();
    pumps_done(&seen);
    assert_eq!(collected(&seen, RelayStream::Stdout), "out");
    assert_eq!(collected(&seen, RelayStream::Stderr), "err");
}

#[tokio::test]
async fn child_output_is_dropped_without_verbose() {
    let (relay, seen) = recording_relay(0);
    let mut child = scoped(relay, async {
        let mut cmd = echo_command();
        cmd.stdout(child_stdio()).stderr(child_stdio());
        cmd.spawn().map(attach).unwrap()
    })
    .await;
    child.wait().unwrap();
    // Without `-v` the child's output goes to /dev/null: there is nothing to pump.
    pumps_done(&seen);
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn outside_a_scope_nothing_is_relayed() {
    assert!(current().is_none());
    assert!(!send_current(RelayStream::Stderr, b"x"));
}
