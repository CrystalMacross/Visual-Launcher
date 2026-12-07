//! The one HTTP client of the launcher.
//!
//! Privacy: no cookies are stored, no `Referer` is sent, only HTTPS is allowed, and the User-Agent names the
//! launcher and its version, nothing about the user or the machine.

use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::error::Result;

pub const USER_AGENT: &str = concat!("CPVP-Launcher/", env!("CARGO_PKG_VERSION"));

pub fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .https_only(true)
        .referer(false)
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(45))
        .pool_max_idle_per_host(64)
        .redirect(reqwest::redirect::Policy::limited(5))
        .build()?)
}

pub async fn get_json<T: DeserializeOwned>(http: &reqwest::Client, url: &str) -> Result<T> {
    Ok(http.get(url).send().await?.error_for_status()?.json().await?)
}

pub async fn get_bytes(http: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    Ok(http.get(url).send().await?.error_for_status()?.bytes().await?.to_vec())
}

/// Fetches `url`, keeping a copy at `cache`. A copy younger than `max_age` is used without asking the server,
/// and an older one when the server cannot be reached (offline start).
pub async fn cached_bytes(
    http: &reqwest::Client,
    url: &str,
    cache: &std::path::Path,
    max_age: Duration,
) -> Result<Vec<u8>> {
    let age = std::fs::metadata(cache).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if age.is_some_and(|age| age < max_age) {
        if let Ok(bytes) = std::fs::read(cache) {
            return Ok(bytes);
        }
    }
    match get_bytes(http, url).await {
        Ok(bytes) => {
            crate::fsutil::write_atomic(cache, &bytes)?;
            Ok(bytes)
        }
        Err(e) => match std::fs::read(cache) {
            Ok(bytes) => {
                log::warn!("{url} not reachable, using the cached copy: {e}");
                Ok(bytes)
            }
            Err(_) => Err(e),
        },
    }
}
