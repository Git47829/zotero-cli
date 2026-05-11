use anyhow::{anyhow, bail, Context, Result};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::json;
use std::time::Duration;

const BASE: &str = "http://127.0.0.1:23119";

#[derive(Debug, Deserialize)]
pub struct Collection {
    pub key: String,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct Library {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub collections: Vec<Collection>,
}

#[derive(Debug, Deserialize)]
struct RpcResponse<T> {
    result: Option<T>,
    error: Option<RpcError>,
}

#[derive(Debug, Deserialize)]
struct RpcError {
    #[allow(dead_code)]
    code: Option<i64>,
    message: String,
}

pub struct BbtClient {
    http: Client,
}

impl BbtClient {
    pub fn new() -> Result<Self> {
        let http = Client::builder()
            .timeout(Duration::from_secs(60))
            .build()
            .context("build HTTP client")?;
        Ok(Self { http })
    }

    pub fn libraries(&self) -> Result<Vec<Library>> {
        let body = json!({
            "jsonrpc": "2.0",
            "method": "user.groups",
            "params": [true],
            "id": 1
        });
        let resp = self
            .http
            .post(format!("{BASE}/better-bibtex/json-rpc"))
            .header("Content-Type", "application/json")
            .header("Accept", "application/json")
            .json(&body)
            .send()
            .map_err(|e| {
                if e.is_connect() {
                    anyhow!(
                        "could not reach Zotero at {BASE} — is Zotero running with the Better BibTeX plugin installed?"
                    )
                } else {
                    anyhow!(e).context("POST json-rpc")
                }
            })?;

        let status = resp.status();
        let text = resp.text().context("read rpc body")?;
        if !status.is_success() {
            bail!("json-rpc returned HTTP {status}: {text}");
        }
        let parsed: RpcResponse<Vec<Library>> =
            serde_json::from_str(&text).with_context(|| format!("parse rpc body: {text}"))?;
        if let Some(err) = parsed.error {
            bail!("json-rpc error: {}", err.message);
        }
        parsed
            .result
            .ok_or_else(|| anyhow!("json-rpc returned no result"))
    }

    pub fn fetch_collection_bib(
        &self,
        library_id: i64,
        collection_key: &str,
        format: &str,
    ) -> Result<String> {
        let url = format!(
            "{BASE}/better-bibtex/collection?/{library_id}/{collection_key}.{format}"
        );
        let resp = self
            .http
            .get(&url)
            .header("Accept", "text/plain")
            .send()
            .with_context(|| format!("GET {url}"))?;
        let status = resp.status();
        let text = resp.text().context("read export body")?;
        if !status.is_success() {
            bail!("pull-export HTTP {status}: {text}");
        }
        Ok(text)
    }
}

pub struct CollectionMatch {
    pub library_id: i64,
    pub library_name: String,
    pub key: String,
    pub name: String,
}

pub fn find_collection(libs: &[Library], query: &str) -> Result<CollectionMatch> {
    let exact: Vec<CollectionMatch> = libs
        .iter()
        .flat_map(|lib| {
            lib.collections.iter().filter_map(move |c| {
                (c.name == query).then(|| CollectionMatch {
                    library_id: lib.id,
                    library_name: lib.name.clone(),
                    key: c.key.clone(),
                    name: c.name.clone(),
                })
            })
        })
        .collect();

    let matches = if exact.is_empty() {
        let q_lower = query.to_lowercase();
        libs.iter()
            .flat_map(|lib| {
                lib.collections.iter().filter_map(|c| {
                    (c.name.to_lowercase() == q_lower).then(|| CollectionMatch {
                        library_id: lib.id,
                        library_name: lib.name.clone(),
                        key: c.key.clone(),
                        name: c.name.clone(),
                    })
                })
            })
            .collect()
    } else {
        exact
    };

    match matches.len() {
        0 => bail!("collection \"{query}\" not found"),
        1 => Ok(matches.into_iter().next().unwrap()),
        _ => {
            let listing = matches
                .iter()
                .map(|m| format!("  - {}/{} (key {})", m.library_name, m.name, m.key))
                .collect::<Vec<_>>()
                .join("\n");
            bail!("collection \"{query}\" is ambiguous, multiple matches:\n{listing}")
        }
    }
}

pub fn count_entries(bib: &str) -> usize {
    bib.lines().filter(|l| l.trim_start().starts_with('@')).count()
}
