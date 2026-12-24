use super::*;
use crate::schema::tests::sample;

fn response(result: i32, schema: Vec<u8>) -> CMsgClientGetUserStatsResponse {
    let mut response = CMsgClientGetUserStatsResponse::new();
    response.set_eresult(result);
    response.set_schema(schema);
    response
}

#[test]
fn an_answer_holds_the_schema() {
    let stats = read(480, &response(OK, sample())).unwrap();
    assert_eq!(stats.schema.achievements.len(), 2);
}

#[test]
fn a_game_without_stats_has_an_empty_schema() {
    let stats = read(480, &response(OK, vec![])).unwrap();
    assert_eq!(stats, UserStats::default());
}

#[test]
fn a_refusal_is_an_error_with_its_code() {
    let error = read(480, &response(2, sample())).unwrap_err();
    assert!(
        matches!(
            error,
            Error::Refused {
                app_id: 480,
                result: 2
            }
        ),
        "{error}"
    );
}

#[test]
fn icon_addresses() {
    assert_eq!(icon_url(440, ""), "");
    assert_eq!(
        icon_url(440, "abc123.jpg"),
        "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/440/abc123.jpg"
    );
    assert_eq!(
        icon_url(440, "https://example.com/i.png"),
        "https://example.com/i.png"
    );
}
