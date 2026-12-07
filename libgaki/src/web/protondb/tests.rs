use super::*;

#[test]
fn the_url_names_the_app() {
    assert_eq!(
        url(1888160),
        "https://www.protondb.com/api/v1/reports/summaries/1888160.json"
    );
}

#[test]
fn a_summary_parses() {
    let body = br#"{"bestReportedTier":"platinum","confidence":"strong","score":0.87,
        "tier":"gold","total":120,"trendingTier":"platinum"}"#;
    assert_eq!(
        parse(body),
        Some(Summary {
            tier: "gold".into(),
            score: 0.87,
            confidence: "strong".into(),
            total: 120,
            trending_tier: "platinum".into(),
            best_reported_tier: "platinum".into(),
        })
    );
}

#[test]
fn anything_else_is_none() {
    assert_eq!(parse(b"<html>not found</html>"), None);
    // A field missing, as before the move (gaki-tui's ProtonData)
    assert_eq!(parse(br#"{"tier":"gold","score":0.5}"#), None);
}
