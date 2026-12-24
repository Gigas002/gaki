//! Steam's servers when its directory can't be read the usual way.

use serde::Deserialize;
use std::net::SocketAddr;

const DIRECTORY: &str =
    "https://api.steampowered.com/ISteamDirectory/GetCMListForConnect/v1/?cellid=0&maxcount=20";

const BUILT_IN: &[&str] = &[
    "155.133.248.33:27017",
    "155.133.246.66:27017",
    "162.254.197.36:27017",
    "162.254.193.47:27017",
    "146.66.152.13:27017",
];

#[derive(Debug, Deserialize)]
struct Envelope {
    response: Response,
}

#[derive(Debug, Deserialize)]
struct Response {
    #[serde(default)]
    serverlist: Vec<String>,
}

/// From the Web API; the built-in list when that fails.
pub(super) async fn endpoints() -> Vec<SocketAddr> {
    match fetch().await {
        Ok(list) if !list.is_empty() => list,
        _ => built_in(),
    }
}

async fn fetch() -> Result<Vec<SocketAddr>, reqwest::Error> {
    let envelope: Envelope = reqwest::get(DIRECTORY).await?.json().await?;
    Ok(parse(&envelope.response.serverlist))
}

fn parse<S: AsRef<str>>(list: &[S]) -> Vec<SocketAddr> {
    list.iter()
        .filter_map(|entry| entry.as_ref().parse().ok())
        .collect()
}

pub(super) fn built_in() -> Vec<SocketAddr> {
    parse(BUILT_IN)
}
