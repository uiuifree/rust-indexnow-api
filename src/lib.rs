//! # indexnow-api
//!
//! Async [IndexNow](https://www.indexnow.org/) client for Rust.
//!
//! IndexNow is an open protocol that lets a website tell search engines the
//! moment a URL is added, updated or deleted, instead of waiting for the next
//! crawl. One request reaches every participating engine: Microsoft Bing,
//! Yandex, Naver, Seznam.cz and Yep. (Google does not support IndexNow.)
//!
//! This crate wraps the `POST /IndexNow` JSON endpoint with a small
//! [`reqwest`]-based client. There is no other runtime dependency; bring your
//! own async runtime such as Tokio.
//!
//! ## Quick start
//!
//! ```no_run
//! use indexnow_api::IndexNowApi;
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // `host` is your site's hostname, `key` is your IndexNow key
//!     // (the same string you host at https://<host>/<key>.txt).
//!     let api = IndexNowApi::new("www.example.com", "7be9fca90b3b4b039983fa8f06e03ee8");
//!
//!     // Up to 10,000 URLs per request. Anything that implements `ToString` works.
//!     api.send_urls(vec![
//!         "https://www.example.com/new-page",
//!         "https://www.example.com/updated-article",
//!     ])
//!     .await?;
//!     Ok(())
//! }
//! ```
//!
//! ## Choosing a search engine endpoint
//!
//! By default requests go to `https://api.indexnow.org`, which forwards the
//! submission to all IndexNow engines. Use [`IndexNowApi::set_search_engine`]
//! to target one engine directly; pass the origin only, the `/IndexNow` path
//! is appended by the crate.
//!
//! ```no_run
//! use indexnow_api::IndexNowApi;
//!
//! # async fn run() -> Result<(), indexnow_api::IndexNowError> {
//! let mut api = IndexNowApi::new("www.example.com", "7be9fca90b3b4b039983fa8f06e03ee8");
//! api.set_search_engine("https://www.bing.com");
//! api.set_key_location("https://www.example.com/keys/7be9fca90b3b4b039983fa8f06e03ee8.txt");
//! api.send_urls(vec!["https://www.example.com/"]).await?;
//! # Ok(())
//! # }
//! ```
//!
//! ## Errors
//!
//! [`send_urls`](IndexNowApi::send_urls) returns [`IndexNowError`] when the
//! request cannot be sent ([`IndexNowError::Connection`]) or the endpoint
//! answers with a status other than 200 or 202 ([`IndexNowError::Status`],
//! carrying the code and the response body). The error implements
//! [`std::error::Error`] and [`std::fmt::Display`].

mod error;
mod http;

use crate::http::HttpClient;
pub use error::*;
use serde::{Deserialize, Serialize};

/// IndexNow client bound to one website (`host`) and one IndexNow key.
///
/// Create it with [`IndexNowApi::new`], optionally change the endpoint with
/// [`set_search_engine`](IndexNowApi::set_search_engine) or the key file
/// location with [`set_key_location`](IndexNowApi::set_key_location), then
/// call [`send_urls`](IndexNowApi::send_urls).
pub struct IndexNowApi {
    search_engine: String,
    host: String,
    key: String,
    key_location: Option<String>,
}

impl IndexNowApi {
    /// Creates a client for `host` authenticated with `key`.
    ///
    /// * `host` – hostname of the site whose URLs you will submit, e.g. `www.example.com`.
    /// * `key` – your IndexNow key: 8 to 128 characters of `a-z`, `A-Z`, `0-9` and `-`.
    ///   The same key must be served as plain text at `https://<host>/<key>.txt`
    ///   (or at the URL given to [`set_key_location`](IndexNowApi::set_key_location)).
    ///
    /// The endpoint defaults to `https://api.indexnow.org`.
    pub fn new<T: ToString, U: ToString>(host: T, key: U) -> IndexNowApi {
        IndexNowApi {
            search_engine: "https://api.indexnow.org".to_string(),
            host: host.to_string(),
            key: key.to_string(),
            key_location: None,
        }
    }

    /// Sets the search engine origin to submit to. Pass the origin without the
    /// `/IndexNow` path, for example `https://www.bing.com` or `https://yandex.com`.
    ///
    /// Default: `https://api.indexnow.org` (shared endpoint that notifies every
    /// participating engine).
    pub fn set_search_engine<T: ToString>(&mut self, search_engine: T) {
        self.search_engine = search_engine.to_string()
    }

    /// Sets the `keyLocation` field: the full URL of your key file when it is
    /// not at the default `https://<host>/<key>.txt`.
    pub fn set_key_location<T: ToString>(&mut self, key_location: T) {
        self.key_location = Some(key_location.to_string())
    }

    /// Submits `urls` to the search engine as one `POST /IndexNow` request.
    ///
    /// All URLs must belong to `host`. IndexNow accepts up to 10,000 URLs per
    /// request. Returns `Ok(())` when the endpoint answers with HTTP 200 or
    /// 202 (accepted, key validation pending), [`IndexNowError::Status`] for
    /// any other status and [`IndexNowError::Connection`] when the request
    /// could not be sent.
    pub async fn send_urls<T: ToString>(&self, urls: Vec<T>) -> Result<(), IndexNowError> {
        HttpClient::post(
            format!("{}/IndexNow", self.search_engine).as_str(),
            SendData {
                url_list: urls.iter().map(|q| q.to_string()).collect(),
                host: self.host.to_string(),
                key: self.key.to_string(),
                key_location: self.key_location.clone(),
            },
        )
        .await
    }
}

/// JSON body of an IndexNow submission
/// (`{"host": ..., "key": ..., "keyLocation": ..., "urlList": [...]}`).
///
/// Built internally by [`IndexNowApi::send_urls`]; exposed for inspection and
/// serialization only.
#[derive(Default, Debug, Serialize, Deserialize, Clone)]
pub struct SendData {
    #[serde(rename = "urlList")]
    url_list: Vec<String>,
    host: String,
    key: String,
    #[serde(rename = "keyLocation")]
    key_location: Option<String>,
}
