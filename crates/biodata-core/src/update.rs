//! Update checking: compares the running version with the latest GitHub release and picks the
//! right download for the current platform. Pure functions, no network – the apps fetch the JSON.

use serde_json::Value;

/// What the app needs to know about the latest release.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Release {
    pub tag: String,
    pub notes: String,
    pub page: String,
    /// Download for this platform (None for the website, which updates by reloading).
    pub asset_url: Option<String>,
    pub asset_name: Option<String>,
}

/// `"vv0.5.1"` → `[0, 5, 1]` (leading letters and anything after the 4th number are ignored).
pub fn version_parts(v: &str) -> Vec<u32> {
    let s = v.trim_start_matches(|c: char| !c.is_ascii_digit());
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            cur.push(c);
        } else {
            if !cur.is_empty() {
                out.push(cur.parse().unwrap_or(0));
                cur.clear();
            }
            if c != '.' || out.len() >= 4 {
                break;
            }
        }
    }
    if !cur.is_empty() && out.len() < 4 {
        out.push(cur.parse().unwrap_or(0));
    }
    out
}

/// True when `latest` is a higher version than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let (a, b) = (version_parts(latest), version_parts(current));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

/// Does a release file belong to `target` ("android", "windows", "macos", "linux")?
pub fn asset_matches(target: &str, name: &str) -> bool {
    match target {
        "android" => name == "Vivah-Biodata.apk",
        "windows" => name.ends_with("-setup.exe") || name.ends_with(".msi"),
        "macos" => name.ends_with(".dmg"),
        "linux" => name.ends_with(".AppImage"),
        _ => false,
    }
}

/// Reads the JSON of `GET /repos/<owner>/<repo>/releases/latest`.
pub fn parse_release(json: &str, target: &str) -> Option<Release> {
    let v: Value = serde_json::from_str(json).ok()?;
    let tag = v.get("tag_name")?.as_str()?.to_string();
    let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let mut r = Release { tag, notes: text("body"), page: text("html_url"), ..Default::default() };
    if let Some(list) = v.get("assets").and_then(Value::as_array) {
        for a in list {
            let name = a.get("name").and_then(Value::as_str).unwrap_or("");
            if asset_matches(target, name) {
                r.asset_name = Some(name.to_string());
                r.asset_url = a.get("browser_download_url").and_then(Value::as_str).map(str::to_string);
                break;
            }
        }
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare() {
        assert!(is_newer("v0.5.0", "0.4.0"));
        assert!(is_newer("vv0.4.10", "0.4.9"));
        assert!(!is_newer("v0.4.0", "0.4.0"));
        assert!(!is_newer("0.3.9", "0.4.0"));
        assert!(is_newer("1.0", "0.9.9"));
        assert_eq!(version_parts("vv0.5.1"), vec![0, 5, 1]);
    }

    #[test]
    fn picks_the_right_download() {
        let j = r#"{"tag_name":"v0.5.0","body":"notes","html_url":"https://x","assets":[
            {"name":"vivah-biodata-web.zip","browser_download_url":"https://x/web.zip"},
            {"name":"Vivah-Biodata.apk","browser_download_url":"https://x/a.apk"},
            {"name":"BiodataApp_0.5.0_x64-setup.exe","browser_download_url":"https://x/w.exe"},
            {"name":"biodata-app_0.5.0_x86_64.AppImage","browser_download_url":"https://x/l.AppImage"}]}"#;
        assert_eq!(parse_release(j, "android").unwrap().asset_url.as_deref(), Some("https://x/a.apk"));
        assert_eq!(parse_release(j, "windows").unwrap().asset_name.as_deref(), Some("BiodataApp_0.5.0_x64-setup.exe"));
        assert_eq!(parse_release(j, "linux").unwrap().asset_url.as_deref(), Some("https://x/l.AppImage"));
        assert_eq!(parse_release(j, "web").unwrap().asset_url, None);
        assert!(parse_release("{}", "web").is_none());
    }
}
