// Based on steam-cdn (Apache-2.0), modified by Aurelia and gaki; see README.md.
use reqwest::Client;
use serde::Deserialize;

use crate::Error;

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ContentServer {
    pub r#type: String,
    pub source_id: u64,
    pub cell_id: Option<u32>,
    pub load: u32,
    pub weighted_load: u32,
    pub num_entries_in_client_list: u32,
    pub host: String,
    pub vhost: String,
    pub https_support: String,
    pub priority_class: u32,
}

#[derive(Debug, Deserialize)]
struct ContentServerDirectoryInner {
    pub servers: Vec<ContentServer>,
}

#[derive(Debug, Deserialize)]
struct ContentServerDirectory {
    pub response: ContentServerDirectoryInner,
}

/// A Steam CDN server, as `GetServersForSteamPipe` lists it.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct CDNServer {
    /// The server's kind, as Steam names it.
    pub r#type: String,
    /// Whether it serves HTTPS.
    pub https: bool,
    /// The host to connect to.
    pub host: String,
    /// The host name to send in requests.
    pub vhost: String,
    /// The port.
    pub port: u16,
    /// The Steam cell (region) the server is in.
    pub cell_id: u32,
    /// Its current load.
    pub load: u32,
    /// Its load weighted by preference; lower is better.
    pub weighted_load: u32,
    /// The token some servers require in each request.
    pub auth_token: Option<String>,
}

/// The CDN servers for `cell_id`, from the public Steam Web API.
pub async fn get_servers_for_steam_pipe(cell_id: u32) -> Result<Vec<CDNServer>, Error> {
    gaki_steam_vent::install_crypto_provider();
    Ok(
        Client::new()
            .get("https://api.steampowered.com/IContentServerDirectoryService/GetServersForSteamPipe/v1/")
            .query(&[("cell_id", cell_id)])
            .send().await?
            .json::<ContentServerDirectory>().await?
            .response
            .servers
            .into_iter()
            .map(|server| {
                // "optional" serves HTTPS too; only "unavailable" is HTTP-only.
                let https = server.https_support != "unavailable";
                CDNServer {
                    r#type: server.r#type,
                    https,
                    host: server.host,
                    vhost: server.vhost,
                    port: if https { 443 } else { 80 },
                    cell_id: server.cell_id.unwrap_or(0),
                    load: server.load,
                    weighted_load: server.weighted_load,
                    auth_token: None,
                }
            })
            .collect::<Vec<CDNServer>>()
    )
}
