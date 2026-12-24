use super::*;

/// Binary KeyValues, as Steam writes them.
pub(crate) enum Kv {
    Text(&'static str),
    Int(i32),
    Float(f32),
    Table(Vec<(&'static str, Kv)>),
}
use Kv::{Int, Table, Text};

pub(crate) fn encode(entries: &[(&str, Kv)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (key, value) in entries {
        out.push(match value {
            Table(_) => 0,
            Text(_) => 1,
            Int(_) => 2,
            Kv::Float(_) => 3,
        });
        out.extend(key.bytes().chain([0]));
        match value {
            Table(entries) => out.extend(encode(entries)),
            Text(text) => out.extend(text.bytes().chain([0])),
            Int(number) => out.extend(number.to_le_bytes()),
            Kv::Float(number) => out.extend(number.to_le_bytes()),
        }
    }
    out.push(8);
    out
}

/// Two achievements (one hidden and protected) in stat 1, an integer and a float stat.
pub(crate) fn sample() -> Vec<u8> {
    let texts = |english, german| {
        Table(vec![
            ("english", Text(english)),
            ("german", Text(german)),
            ("token", Text("NEW_ACHIEVEMENT_1_0_NAME")),
        ])
    };
    encode(&[(
        "480",
        Table(vec![
            ("gamename", Text("Spacewar")),
            (
                "stats",
                Table(vec![
                    (
                        "1",
                        Table(vec![
                            ("type", Int(4)),
                            (
                                "bits",
                                Table(vec![
                                    (
                                        "0",
                                        Table(vec![
                                            ("name", Text("ACH_WIN")),
                                            (
                                                "display",
                                                Table(vec![
                                                    ("name", texts("Winner", "Sieger")),
                                                    ("desc", texts("Win once", "")),
                                                    ("hidden", Text("0")),
                                                    ("icon", Text("on.jpg")),
                                                    ("icon_gray", Text("off.jpg")),
                                                ]),
                                            ),
                                        ]),
                                    ),
                                    (
                                        "31",
                                        Table(vec![
                                            ("name", Text("ACH_SERVER")),
                                            ("permission", Int(1)),
                                            ("display", Table(vec![("hidden", Int(1))])),
                                        ]),
                                    ),
                                    ("32", Table(vec![("name", Text("OUT_OF_RANGE"))])),
                                    ("2", Table(vec![("name", Text(""))])),
                                ]),
                            ),
                        ]),
                    ),
                    (
                        "2",
                        Table(vec![
                            ("type", Text("INT")),
                            ("name", Text("NumWins")),
                            ("display", Table(vec![("name", Text("Wins"))])),
                            ("min", Text("0")),
                            ("max", Int(100)),
                            ("incrementonly", Int(1)),
                            ("permission", Text("2")),
                        ]),
                    ),
                    (
                        "3",
                        Table(vec![
                            ("type", Text("2")),
                            ("name", Text("Distance")),
                            ("default", Kv::Float(1.5)),
                        ]),
                    ),
                    ("4", Table(vec![("type", Int(9)), ("name", Text("Odd"))])),
                ]),
            ),
        ]),
    )])
}

#[test]
fn reads_achievements_with_their_bit_and_permission() {
    let schema = Schema::parse(&sample()).unwrap();
    let names: Vec<_> = schema.achievements.iter().map(|a| &a.api_name).collect();
    assert_eq!(names, ["ACH_WIN", "ACH_SERVER"]);

    let win = &schema.achievements[0];
    assert_eq!((win.stat_id, win.bit, win.hidden), (1, 0, false));
    assert_eq!(
        (win.icon.as_str(), win.icon_locked.as_str()),
        ("on.jpg", "off.jpg")
    );
    assert!(!win.permission.is_protected());

    let server = &schema.achievements[1];
    assert_eq!((server.stat_id, server.bit, server.hidden), (1, 31, true));
    assert!(server.permission.is_protected());
}

#[test]
fn texts_fall_back_to_english() {
    let schema = Schema::parse(&sample()).unwrap();
    let win = &schema.achievements[0];
    assert_eq!(win.name.get("german"), Some("Sieger"));
    assert_eq!(win.name.get("french"), Some("Winner"));
    assert_eq!(
        win.description.get("german"),
        Some("Win once"),
        "empty is untranslated"
    );
    assert_eq!(schema.achievements[1].name.get("english"), None);
}

#[test]
fn reads_stats_of_both_schema_ages() {
    let schema = Schema::parse(&sample()).unwrap();
    assert_eq!(schema.stats.len(), 2, "an unknown type is left out");
    let wins = &schema.stats[0];
    assert_eq!(wins.kind, StatKind::Integer);
    assert_eq!((wins.min, wins.max), (Some(0.0), Some(100.0)));
    assert_eq!(wins.name.get("english"), Some("Wins"));
    assert!(wins.increment_only && wins.permission.is_protected());
    let distance = &schema.stats[1];
    assert_eq!((distance.kind, distance.default), (StatKind::Float, 1.5));
    assert_eq!(distance.max_change, None);
}

#[test]
fn names_match_exactly_first_then_in_any_case() {
    let mut schema = Schema::parse(&sample()).unwrap();
    assert_eq!(schema.achievement("ach_win").unwrap().api_name, "ACH_WIN");
    let mut other = schema.achievements[0].clone();
    other.api_name = "ach_win".into();
    schema.achievements.push(other);
    assert_eq!(schema.achievement("ach_win").unwrap().api_name, "ach_win");
    assert_eq!(schema.achievement("nope"), None);
}

#[test]
fn garbage_is_an_error_not_a_crash() {
    for bytes in [&b""[..], b"\x01", b"not a schema"] {
        assert!(matches!(Schema::parse(bytes), Err(Error::Schema(_))));
    }
    let whole = sample();
    for end in 0..whole.len() {
        // Cut short, it may still hold entries; it must only never panic.
        let _ = Schema::parse(&whole[..end]);
    }
}

/// Overflowed even a 16 MiB stack, which aborts the process: no error can be caught.
#[test]
fn a_run_of_zeros_is_an_error_not_a_stack_overflow() {
    let error = Schema::parse(&[0; 200_000]).unwrap_err();
    assert!(error.to_string().contains("nests too deeply"), "{error}");
}
