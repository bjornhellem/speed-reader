// Release builds on Windows open no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Speed Reader: the page in ../src is the whole interface.
// Rust only fetches web pages, because the web view itself is blocked
// from reading other sites.

use std::time::Duration;

/// Pages larger than this are refused; no article is anywhere near it.
const MAX_BYTES: usize = 8 * 1024 * 1024;

/// A normal browser identity: many news sites refuse unknown clients.
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";

/// Fetches an http(s) URL and returns its body as text, for the page to extract.
#[tauri::command]
async fn fetch_page(url: String) -> Result<String, String> {
    let parsed = reqwest::Url::parse(url.trim()).map_err(|_| "That is not a valid web address.".to_string())?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err("Only http and https addresses can be fetched.".into());
    }

    let client = reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;

    let mut resp = client
        .get(parsed)
        .header("Accept", "text/html,application/xhtml+xml,application/json;q=0.9,*/*;q=0.8")
        .header("Accept-Language", "nb,no;q=0.9,en;q=0.8")
        .send()
        .await
        .map_err(|e| format!("Could not reach the page: {}", without_url(&e)))?;

    let status = resp.status();
    if !status.is_success() {
        return Err(format!("The site answered {status}."));
    }
    if resp.content_length().is_some_and(|n| n as usize > MAX_BYTES) {
        return Err("The page is too large.".into());
    }

    // Read in chunks so an endless or huge response is cut off.
    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|e| format!("The download failed: {}", without_url(&e)))? {
        body.extend_from_slice(&chunk);
        if body.len() > MAX_BYTES {
            return Err("The page is too large.".into());
        }
    }
    Ok(String::from_utf8_lossy(&body).into_owned())
}

/// reqwest errors repeat the whole URL; the user already knows it.
fn without_url(e: &reqwest::Error) -> String {
    let mut msg = e.to_string();
    if let Some(u) = e.url() {
        msg = msg.replace(&format!(" for url ({u})"), "");
    }
    msg
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![fetch_page])
        .run(tauri::generate_context!())
        .expect("error while running Speed Reader");
}

#[cfg(test)]
mod tests {
    use super::fetch_page;
    use tauri::async_runtime::block_on;

    #[test]
    #[ignore = "uses the network"]
    fn fetches_real_pages() {
        for url in [
            "https://en.wikipedia.org/w/api.php?action=query&prop=extracts&explaintext=1&format=json&titles=Speed_reading",
            "https://www.bbc.com/news",
            "https://www.nrk.no/",
        ] {
            let body = block_on(fetch_page(url.into())).unwrap_or_else(|e| panic!("{url}: {e}"));
            assert!(body.len() > 5_000, "{url}: only {} bytes", body.len());
        }
    }

    #[test]
    fn refuses_other_schemes_and_junk() {
        assert!(block_on(fetch_page("file:///etc/passwd".into())).is_err());
        assert!(block_on(fetch_page("ftp://example.com/".into())).is_err());
        assert!(block_on(fetch_page("not a url".into())).is_err());
    }
}
