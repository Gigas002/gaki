use super::*;

#[tokio::test]
async fn a_failed_request_is_a_miss() {
    let fetcher = Fetcher::new(Duration::from_secs(5)).unwrap();
    // Nothing listens on the discard port; the connection is refused.
    assert_eq!(fetcher.get("http://127.0.0.1:9/").await, None);
    assert_eq!(fetcher.get("not a url").await, None);
}
