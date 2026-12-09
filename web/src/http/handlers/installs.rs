use std::time::Duration;

use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

const REPO: &str = "PatrickePatate/crate";

/// Download links for each OS, read from the latest GitHub release (built by .github/workflows/release.yml)...
pub async fn show() -> Page {
    let base = laravel::config().app.url.trim_end_matches('/').to_string();
    let release = latest_release().await;
    let version = release.as_ref().and_then(|r| r["tag_name"].as_str()).map(str::to_owned);
    let assets: Vec<(String, String)> = release
        .as_ref()
        .and_then(|r| r["assets"].as_array())
        .into_iter()
        .flatten()
        .filter_map(|a| Some((a["name"].as_str()?.to_owned(), a["browser_download_url"].as_str()?.to_owned())))
        .collect();
    let pick = |suffixes: &[&str]| -> Vec<Value> {
        assets
            .iter()
            .filter(|(name, _)| suffixes.iter().any(|s| name.ends_with(s)))
            .map(|(name, url)| json!({ "name": name, "url": url }))
            .collect()
    };

    inertia::render(
        "Install",
        props! {
            version,
            server_url => base,
            releases_url => format!("https://github.com/{REPO}/releases/latest"),
            windows => pick(&["-setup.exe", ".msi"]),
            macos => pick(&[".dmg"]),
            linux => pick(&[".deb", ".rpm", ".AppImage"]),
        },
    )
}

async fn latest_release() -> Option<Value> {
    let client = reqwest::Client::builder().timeout(Duration::from_secs(4)).user_agent("crate-web").build().ok()?;
    let response = client.get(format!("https://api.github.com/repos/{REPO}/releases/latest")).send().await.ok()?;
    response.error_for_status().ok()?.json().await.ok()
}
