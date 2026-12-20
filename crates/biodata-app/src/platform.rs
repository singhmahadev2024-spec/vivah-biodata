//! Platform adapters. Everything that touches the host (storage, files, print,
//! share, clipboard) lives here, behind plain async functions, so the views never
//! contain browser code. The webview behind web, desktop and Android is the same
//! engine family, so one JS-backed implementation serves all three; a target that
//! needs something different (e.g. a native Android share sheet) only has to
//! change this file.

use biodata_core::Date;
use dioxus::prelude::*;

const DRAFT_KEY: &str = "vivah_biodata_v1";
const LIBRARY_KEY: &str = "vivah_library_v1";

pub struct Boot {
    pub today: Option<Date>,
    pub draft: String,
    pub library: String,
}

pub async fn boot() -> Boot {
    let js = format!(
        r#"
var d = new Date();
dioxus.send(d.getFullYear() + "-" + (d.getMonth() + 1) + "-" + d.getDate());
var a = "", b = "";
try {{ a = localStorage.getItem("{DRAFT_KEY}") || ""; b = localStorage.getItem("{LIBRARY_KEY}") || ""; }} catch (e) {{}}
dioxus.send(a); dioxus.send(b);
"#
    );
    let mut ev = document::eval(&js);
    let today = ev.recv::<String>().await.ok().and_then(|s| Date::parse(&s));
    let draft = ev.recv::<String>().await.unwrap_or_default();
    let library = ev.recv::<String>().await.unwrap_or_default();
    Boot {
        today,
        draft,
        library,
    }
}

fn store(key: &str, value: String) {
    let js = format!(
        r#"var v = await dioxus.recv(); try {{ localStorage.setItem("{key}", v); }} catch (e) {{}}"#
    );
    let ev = document::eval(&js);
    let _ = ev.send(value);
}

pub fn save_draft(json: String) {
    store(DRAFT_KEY, json);
}

pub fn save_library(json: String) {
    store(LIBRARY_KEY, json);
}

/// Wait without blocking the UI (portable across web/desktop/mobile).
pub async fn sleep_ms(ms: u32) {
    let mut ev = document::eval(&format!(
        "await new Promise(function(r){{setTimeout(r,{ms})}}); dioxus.send(1);"
    ));
    let _ = ev.recv::<i32>().await;
}

/// A file the Android app has just saved (for the "Saved" dialog and sharing).
#[derive(Clone, PartialEq, Debug)]
pub struct Saved {
    /// Human-readable location, e.g. `Downloads/Vivah Biodata/Name.pdf`.
    pub place: String,
    /// `content://` address other apps can read; empty when it can't be shared.
    pub uri: String,
}

static LAST_SAVED: std::sync::Mutex<Option<Saved>> = std::sync::Mutex::new(None);

/// The native bridge answers `Saved to <place>\u{1}<uri>`; remember the details, return the message.
#[cfg_attr(feature = "desktop", allow(dead_code))]
fn note_saved(reply: String) -> String {
    match reply.split_once('\u{1}') {
        Some((msg, uri)) => {
            let place = msg.strip_prefix("Saved to ").unwrap_or(msg).to_string();
            if let Ok(mut g) = LAST_SAVED.lock() {
                *g = Some(Saved { place, uri: uri.to_string() });
            }
            msg.to_string()
        }
        None => reply,
    }
}

/// Details of the file saved by the last `download*` call (Android only), once.
pub fn take_saved() -> Option<Saved> {
    LAST_SAVED.lock().ok().and_then(|mut g| g.take())
}

pub fn set_saved(s: Saved) {
    if let Ok(mut g) = LAST_SAVED.lock() {
        *g = Some(s);
    }
}

/// Save a text file. Returns a short message for the status bar.
/// On Android this goes through the native bridge (MediaStore Downloads); elsewhere a normal download.
pub async fn download(name: &str, mime: &str, text: String) -> String {
    #[cfg(feature = "desktop")]
    {
        let _ = mime;
        return save_desktop(name, text.as_bytes());
    }
    #[cfg(not(feature = "desktop"))]
    download_js(name, mime, text).await
}

/// Desktop web views ignore download links, so the app writes the file itself
/// (Downloads/Vivah Biodata, never overwriting an existing file).
#[cfg(feature = "desktop")]
fn save_desktop(name: &str, bytes: &[u8]) -> String {
    let base = dirs::download_dir().or_else(dirs::document_dir).or_else(dirs::home_dir);
    let Some(base) = base else { return "Couldn't find a folder to save into.".into() };
    let dir = base.join("Vivah Biodata");
    if std::fs::create_dir_all(&dir).is_err() {
        return "Couldn't create the Vivah Biodata folder.".into();
    }
    let clean: String = name.chars().map(|c| if "/\\:*?\"<>|".contains(c) { '_' } else { c }).collect();
    let (stem, ext) = match clean.rsplit_once('.') {
        Some((s, e)) => (s.to_string(), format!(".{e}")),
        None => (clean.clone(), String::new()),
    };
    let mut path = dir.join(&clean);
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{stem} ({n}){ext}"));
        n += 1;
    }
    match std::fs::write(&path, bytes) {
        Ok(()) => format!("Saved to {}", path.display()),
        Err(_) => "Couldn't save the file.".into(),
    }
}

#[cfg(not(feature = "desktop"))]
async fn download_js(name: &str, mime: &str, text: String) -> String {
    let mut ev = document::eval(
        r#"
var name = await dioxus.recv(); var mime = await dioxus.recv(); var text = await dioxus.recv();
var N = window.AndroidNative;
if (N && N.saveText) {
  var r = String(N.saveText(name, mime, text));
  dioxus.send(r.indexOf("ok:") === 0 ? "Saved to " + r.slice(3).replace("|", "\u0001") : "Couldn't save the file.");
} else {
  var blob = new Blob([text], { type: mime });
  var a = document.createElement("a");
  a.href = URL.createObjectURL(blob); a.download = name;
  document.body.appendChild(a); a.click(); a.remove();
  dioxus.send("Downloaded " + name);
}
"#,
    );
    let _ = ev.send(name.to_string());
    let _ = ev.send(mime.to_string());
    let _ = ev.send(text);
    note_saved(ev.recv::<String>().await.unwrap_or_else(|_| "Couldn't save the file.".into()))
}

/// Save a `data:` URL (e.g. the PNG picture).
pub async fn download_data_url(name: &str, mime: &str, data_url: String) -> String {
    #[cfg(feature = "desktop")]
    {
        use base64::Engine;
        let _ = mime;
        let b64 = data_url.split_once(',').map(|x| x.1).unwrap_or("");
        return match base64::engine::general_purpose::STANDARD.decode(b64) {
            Ok(bytes) => save_desktop(name, &bytes),
            Err(_) => "Couldn't save the file.".into(),
        };
    }
    #[cfg(not(feature = "desktop"))]
    download_data_url_js(name, mime, data_url).await
}

#[cfg(not(feature = "desktop"))]
async fn download_data_url_js(name: &str, mime: &str, data_url: String) -> String {
    let mut ev = document::eval(
        r#"
var name = await dioxus.recv(); var mime = await dioxus.recv(); var url = await dioxus.recv();
var N = window.AndroidNative;
if (N && N.saveBase64) {
  var r = String(N.saveBase64(name, mime, url.slice(url.indexOf(",") + 1)));
  dioxus.send(r.indexOf("ok:") === 0 ? "Saved to " + r.slice(3).replace("|", "\u0001") : "Couldn't save the file.");
} else {
  var a = document.createElement("a"); a.href = url; a.download = name;
  document.body.appendChild(a); a.click(); a.remove();
  dioxus.send("Downloaded " + name);
}
"#,
    );
    let _ = ev.send(name.to_string());
    let _ = ev.send(mime.to_string());
    let _ = ev.send(data_url);
    note_saved(ev.recv::<String>().await.unwrap_or_else(|_| "Couldn't save the file.".into()))
}

/// Draw the preview page(s) into one PNG (1.5x resolution) and return it as a data URL.
pub async fn export_png() -> Option<String> {
    pick(
        r#"
try {
  var f = document.getElementById("preview");
  var d = f && f.contentDocument;
  if (!d) { dioxus.send(""); return; }
  var clone = d.documentElement.cloneNode(true);
  [].slice.call(clone.querySelectorAll("script")).forEach(function (s) { s.remove(); });
  var sheet = d.querySelector(".sheet");
  var w = Math.round(sheet.getBoundingClientRect().width), h = Math.round(sheet.getBoundingClientRect().height);
  var xml = new XMLSerializer().serializeToString(clone);
  var svg = '<svg xmlns="http://www.w3.org/2000/svg" width="' + w + '" height="' + h + '"><foreignObject width="100%" height="100%">' + xml + '</foreignObject></svg>';
  var img = new Image();
  img.onload = function () {
    var scale = Math.min(1.5, 16000 / h), c = document.createElement("canvas");
    c.width = Math.round(w * scale); c.height = Math.round(h * scale);
    var g = c.getContext("2d"); g.scale(scale, scale); g.drawImage(img, 0, 0);
    try { dioxus.send(c.toDataURL("image/png")); } catch (e) { dioxus.send(""); }
  };
  img.onerror = function () { dioxus.send(""); };
  img.src = "data:image/svg+xml;charset=utf-8," + encodeURIComponent(svg);
} catch (e) { dioxus.send(""); }
"#,
    )
    .await
    .filter(|s| s.starts_with("data:image/png"))
}

/// Build a PDF (one sharp image per page) from the preview, with no print dialog involved.
/// Returns a `data:application/pdf;base64,…` URL.
pub async fn export_pdf(paper: &str) -> Option<String> {
    let js = include_str!("pdf.js").replace("__PAPER__", paper);
    pick(&js).await.filter(|s| s.starts_with("data:application/pdf"))
}

async fn pick(js: &str) -> Option<String> {
    let mut ev = document::eval(js);
    ev.recv::<String>().await.ok().filter(|s| !s.is_empty())
}

/// Pick an image and return it downscaled to max 700px as a JPEG data URL.
pub async fn pick_photo() -> Option<String> {
    pick(
        r#"
var input = document.createElement("input");
input.type = "file"; input.accept = "image/*";
input.oncancel = function () { dioxus.send(""); };
input.onchange = function () {
  var f = input.files && input.files[0];
  if (!f) { dioxus.send(""); return; }
  var url = URL.createObjectURL(f), img = new Image();
  img.onload = function () {
    var max = 700, w = img.width, h = img.height, s = Math.min(1, max / Math.max(w, h));
    w = Math.round(w * s); h = Math.round(h * s);
    var c = document.createElement("canvas"); c.width = w; c.height = h;
    c.getContext("2d").drawImage(img, 0, 0, w, h);
    URL.revokeObjectURL(url);
    dioxus.send(c.toDataURL("image/jpeg", 0.85));
  };
  img.onerror = function () { dioxus.send(""); };
  img.src = url;
};
input.click();
"#,
    )
    .await
    .filter(|s| s.starts_with("data:image/"))
}

pub async fn pick_json() -> Option<String> {
    pick(
        r#"
var input = document.createElement("input");
input.type = "file"; input.accept = ".json,application/json";
input.oncancel = function () { dioxus.send(""); };
input.onchange = function () {
  var f = input.files && input.files[0];
  if (!f) { dioxus.send(""); return; }
  var r = new FileReader();
  r.onload = function () { dioxus.send(String(r.result)); };
  r.onerror = function () { dioxus.send(""); };
  r.readAsText(f);
};
input.click();
"#,
    )
    .await
}

async fn flag(js: &str, payload: Vec<String>) -> bool {
    let mut ev = document::eval(js);
    for p in payload {
        let _ = ev.send(p);
    }
    ev.recv::<String>().await.map(|s| s == "ok").unwrap_or(false)
}

/// Waits a little so the UI can finish re-rendering.
pub async fn delay_ms(ms: u32) {
    flag(&format!("setTimeout(function(){{ dioxus.send('ok'); }}, {ms});"), vec![]).await;
}

/// Opens the print dialog (Android: the system print UI with "Save as PDF").
/// `false` when the host has no print support.
pub async fn print(html: String, paper: &str, job: String) -> bool {
    flag(
        r#"
var html = await dioxus.recv(); var paper = await dioxus.recv(); var job = await dioxus.recv();
var N = window.AndroidNative;
try {
  if (N && N.printHtml) { dioxus.send(N.printHtml(job, html, paper) ? "ok" : "no"); return; }
  var f = document.getElementById("preview");
  if (f && f.contentWindow && typeof f.contentWindow.print === "function") {
    f.contentWindow.focus(); f.contentWindow.print(); dioxus.send("ok");
  } else { dioxus.send("no"); }
} catch (e) { dioxus.send("no"); }
"#,
        vec![html, paper.to_string(), job],
    )
    .await
}

/// Result of asking the Android app to build a PDF itself.
pub enum NativePdf {
    /// Not running in the Android app.
    Unavailable,
    Saved(Saved),
    /// Android could not do it (message for the log); fall back to the print dialog.
    Failed(String),
}

/// Android: build the PDF natively from the biodata HTML (no print dialog, no preview needed),
/// save it to Downloads and post a notification. Everything else: `Unavailable`.
pub async fn make_pdf_native(html: String, paper: &str, name: String) -> NativePdf {
    let r = text(
        r#"
var html = await dioxus.recv(); var paper = await dioxus.recv(); var name = await dioxus.recv();
var N = window.AndroidNative;
if (!(N && N.makePdf && N.pdfStatus)) { dioxus.send("none"); return; }
try {
  var id = "p" + Date.now();
  N.makePdf(id, name, html, paper);
  for (var i = 0; i < 300; i++) {
    await new Promise(function (r) { setTimeout(r, 150); });
    var s = String(N.pdfStatus(id));
    if (s !== "pending") { dioxus.send(s); return; }
  }
  dioxus.send("error:timed out");
} catch (e) { dioxus.send("error:" + e); }
"#,
        vec![html, paper.to_string(), name],
    )
    .await
    .unwrap_or_else(|| "none".into());
    if r == "none" {
        NativePdf::Unavailable
    } else if let Some(rest) = r.strip_prefix("ok:") {
        let (place, uri) = rest.split_once('|').unwrap_or((rest, ""));
        NativePdf::Saved(Saved { place: place.to_string(), uri: uri.to_string() })
    } else {
        NativePdf::Failed(r.trim_start_matches("error:").to_string())
    }
}

/// Android: share a saved file. `pkg` targets one app (e.g. `com.whatsapp`), empty = share sheet.
pub async fn share_file(uri: &str, mime: &str, title: &str, text_body: &str, pkg: &str) -> bool {
    flag(
        r#"
var u = await dioxus.recv(); var m = await dioxus.recv(); var t = await dioxus.recv(); var x = await dioxus.recv(); var p = await dioxus.recv();
var N = window.AndroidNative;
try { dioxus.send(N && N.shareFile && N.shareFile(u, m, t, x, p) ? "ok" : "no"); } catch (e) { dioxus.send("no"); }
"#,
        vec![uri.into(), mime.into(), title.into(), text_body.into(), pkg.into()],
    )
    .await
}

/// Android: open a saved file in the app that handles it.
pub async fn open_file(uri: &str, mime: &str) -> bool {
    flag(
        r#"
var u = await dioxus.recv(); var m = await dioxus.recv();
var N = window.AndroidNative;
try { dioxus.send(N && N.openFile && N.openFile(u, m) ? "ok" : "no"); } catch (e) { dioxus.send("no"); }
"#,
        vec![uri.into(), mime.into()],
    )
    .await
}

/// Browsers / PWAs: share a PDF file through the system share sheet when it can take files.
pub async fn share_pdf_web(name: &str, data_url: String, title: &str) -> bool {
    flag(
        r#"
var name = await dioxus.recv(); var url = await dioxus.recv(); var title = await dioxus.recv();
try {
  var b = atob(url.slice(url.indexOf(",") + 1)), a = new Uint8Array(b.length);
  for (var i = 0; i < b.length; i++) a[i] = b.charCodeAt(i);
  var file = new File([a], name, { type: "application/pdf" });
  if (navigator.canShare && navigator.canShare({ files: [file] })) {
    await navigator.share({ files: [file], title: title });
    dioxus.send("ok");
  } else { dioxus.send("no"); }
} catch (e) { dioxus.send(e && e.name === "AbortError" ? "ok" : "no"); }
"#,
        vec![name.into(), data_url, title.into()],
    )
    .await
}

pub async fn copy_text(text: String) -> bool {
    flag(
        r#"
var t = await dioxus.recv();
var N = window.AndroidNative;
if (N && N.copyText) { dioxus.send(N.copyText(t) ? "ok" : "no"); return; }
try {
  if (navigator.clipboard && navigator.clipboard.writeText) { await navigator.clipboard.writeText(t); dioxus.send("ok"); return; }
} catch (e) {}
try {
  var a = document.createElement("textarea"); a.value = t; document.body.appendChild(a);
  a.select(); var ok = document.execCommand("copy"); a.remove(); dioxus.send(ok ? "ok" : "no");
} catch (e) { dioxus.send("no"); }
"#,
        vec![text],
    )
    .await
}

pub async fn open_url(url: String) -> bool {
    #[cfg(feature = "desktop")]
    if open::that(url.as_str()).is_ok() {
        return true;
    }
    flag(
        r#"var u = await dioxus.recv(); var N = window.AndroidNative;
try { if (N && N.openUrl) { dioxus.send(N.openUrl(u) ? "ok" : "no"); return; }
var w = window.open(u, "_blank"); dioxus.send(w ? "ok" : "no"); } catch (e) { dioxus.send("no"); }"#,
        vec![url],
    )
    .await
}

/// System share sheet where the webview offers one (most phones, Safari, Edge).
pub async fn share(title: String, text: String) -> bool {
    flag(
        r#"
var t = await dioxus.recv(); var x = await dioxus.recv();
var N = window.AndroidNative;
try {
  if (N && N.shareText) { dioxus.send(N.shareText(t, x) ? "ok" : "no"); return; }
  if (navigator.share) { await navigator.share({ title: t, text: x }); dioxus.send("ok"); } else { dioxus.send("no"); }
} catch (e) { dioxus.send(e && e.name === "AbortError" ? "ok" : "no"); }
"#,
        vec![title, text],
    )
    .await
}

/// Percent-encode for use in a URL query value.
pub fn url_encode(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            o.push(b as char);
        } else {
            o.push_str(&format!("%{b:02X}"));
        }
    }
    o
}

/// Fits the A4 preview into its pane; `zoom` 0 = fit width, otherwise percent.
pub fn fit_preview(zoom: u32) {
    document::eval(&format!(
        r#"
window.__zoom = {zoom};
window.__fitPreview = function () {{
  var f = document.getElementById("preview"), box = document.getElementById("sheetbox"), pane = document.getElementById("pane-preview");
  if (!f || !box || !pane) return;
  try {{ var d = f.contentDocument; if (d && d.documentElement) {{ f.style.height = Math.max(1123, d.documentElement.scrollHeight) + "px"; }} }} catch (e) {{}}
  var avail = pane.clientWidth - 28; if (avail <= 0) return;
  var s = window.__zoom ? window.__zoom / 100 : Math.min(1, avail / 794);
  f.style.transformOrigin = "top left"; f.style.transform = "scale(" + s + ")";
  box.style.width = (794 * s) + "px"; box.style.height = (f.offsetHeight * s) + "px";
}};
if (!window.__fitBound) {{ window.__fitBound = true; window.addEventListener("resize", function () {{ window.__fitPreview(); }}); }}
setTimeout(window.__fitPreview, 60); setTimeout(window.__fitPreview, 300);
"#
    ));
}

// ───────────────────────── anonymous usage statistics ─────────────────────────
// Sent only when the build has a server address (VIVAH_ANALYTICS_URL) AND the user said yes.
// Only event names and a few short settings (template id, language, export kind) are sent –
// never the biodata content.

/// Server address baked in at build time; `None` disables the feature completely.
pub fn analytics_url() -> Option<&'static str> {
    option_env!("VIVAH_ANALYTICS_URL").filter(|s| !s.is_empty())
}

/// Stored answer: `Some(true)` agreed, `Some(false)` declined, `None` not asked yet.
pub async fn get_consent() -> Option<bool> {
    let mut ev = document::eval(
        r#"var v = ""; try { v = localStorage.getItem("vb_consent") || ""; } catch (e) {} dioxus.send(v);"#,
    );
    match ev.recv::<String>().await.ok().as_deref() {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

pub fn set_consent(on: bool) {
    let js = format!(
        r#"try {{ localStorage.setItem("vb_consent", "{}"); if (!{}) {{ localStorage.removeItem("vb_sid"); window.__vbq = []; }} }} catch (e) {{}}"#,
        if on { "1" } else { "0" },
        on
    );
    let _ = document::eval(&js);
}

/// Queue one event; events are sent in small batches a moment later.
pub fn track(name: &str, props_json: &str, lang: &str) {
    let Some(url) = analytics_url() else { return };
    let platform = if cfg!(feature = "desktop") {
        "desktop"
    } else if cfg!(feature = "mobile") {
        "android"
    } else {
        "web"
    };
    let js = format!(
        r#"
try {{
  if (localStorage.getItem("vb_consent") !== "1") {{ return; }}
  var id = localStorage.getItem("vb_sid");
  if (!id) {{ var a = new Uint8Array(12); crypto.getRandomValues(a); id = Array.from(a, function (x) {{ return ("0" + x.toString(16)).slice(-2); }}).join(""); localStorage.setItem("vb_sid", id); }}
  window.__vbq = window.__vbq || [];
  window.__vblang = {lang:?};
  // While the app is open and visible, say "still here" once a minute so the admin sees live visitors.
  if (!window.__vbhb) {{
    window.__vbhb = setInterval(function () {{
      try {{
        if (document.visibilityState === "hidden" || localStorage.getItem("vb_consent") !== "1") return;
        var sid = localStorage.getItem("vb_sid"); if (!sid) return;
        fetch({url:?} + "/api/events", {{ method: "POST", headers: {{ "content-type": "application/json" }}, keepalive: true,
          body: JSON.stringify({{ session: sid, platform: "{platform}", version: "{version}", lang: window.__vblang || "", events: [{{ name: "heartbeat", props: {{}} }}] }}) }}).catch(function () {{}});
      }} catch (e) {{}}
    }}, 60000);
  }}
  window.__vbq.push({{ name: {name:?}, props: {props_json} }});
  if (!window.__vbt) {{
    window.__vbt = setTimeout(function () {{
      var evs = window.__vbq.splice(0, 50); window.__vbt = null;
      if (!evs.length) return;
      fetch({url:?} + "/api/events", {{ method: "POST", headers: {{ "content-type": "application/json" }}, keepalive: true,
        body: JSON.stringify({{ session: id, platform: "{platform}", version: "{version}", lang: {lang:?}, events: evs }}) }}).catch(function () {{}});
    }}, 1500);
  }}
}} catch (e) {{}}
"#,
        version = env!("CARGO_PKG_VERSION"),
    );
    let _ = document::eval(&js);
}

// ───────────────────────── updates ─────────────────────────

pub const REPO: &str = "singhmahadev2024-spec/vivah-biodata";
/// Public page that picks the right download for any device (GitHub Pages).
pub const DOWNLOAD_PAGE: &str = "https://singhmahadev2024-spec.github.io/vivah-biodata/download.html";

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Which download belongs to this build: android / windows / macos / linux / web.
pub fn update_target() -> &'static str {
    if cfg!(target_os = "android") || cfg!(feature = "mobile") {
        "android"
    } else if cfg!(feature = "desktop") {
        if cfg!(target_os = "windows") {
            "windows"
        } else if cfg!(target_os = "macos") {
            "macos"
        } else {
            "linux"
        }
    } else {
        "web"
    }
}

async fn text(js: &str, payload: Vec<String>) -> Option<String> {
    let mut ev = document::eval(js);
    for p in payload {
        let _ = ev.send(p);
    }
    ev.recv::<String>().await.ok()
}

/// JSON of the latest GitHub release, or None when offline / rate limited.
pub async fn fetch_latest_release() -> Option<String> {
    let js = format!(
        r#"
try {{
  var r = await fetch("https://api.github.com/repos/{REPO}/releases/latest", {{ headers: {{ "Accept": "application/vnd.github+json" }}, cache: "no-store" }});
  dioxus.send(r.ok ? await r.text() : "");
}} catch (e) {{ dioxus.send(""); }}
"#
    );
    text(&js, vec![]).await.filter(|s| !s.is_empty())
}

/// Calls a method of the Android bridge (`window.AndroidNative`); None when not on Android.
pub async fn android_call(method: &str, args_json: &str) -> Option<String> {
    text(
        r#"
var m = await dioxus.recv(); var a = JSON.parse(await dioxus.recv());
var N = window.AndroidNative;
try { dioxus.send(N && N[m] ? String(N[m].apply(N, a)) : ""); } catch (e) { dioxus.send("error:" + e); }
"#,
        vec![method.to_string(), args_json.to_string()],
    )
    .await
    .filter(|s| !s.is_empty())
}

pub async fn ls_get(key: &str) -> Option<String> {
    text(
        r#"var k = await dioxus.recv(); try { dioxus.send(localStorage.getItem(k) || ""); } catch (e) { dioxus.send(""); }"#,
        vec![key.to_string()],
    )
    .await
    .filter(|s| !s.is_empty())
}

pub fn ls_set(key: &str, value: &str) {
    let ev = document::eval(r#"var k = await dioxus.recv(); var v = await dioxus.recv(); try { localStorage.setItem(k, v); } catch (e) {}"#);
    let _ = ev.send(key.to_string());
    let _ = ev.send(value.to_string());
}

/// Website: drop cached files and reload so the newest published version loads.
pub async fn reload_fresh() {
    let _ = document::eval(
        r#"(async function () {
  try { if (window.caches) { var ks = await caches.keys(); for (var k of ks) await caches.delete(k); } } catch (e) {}
  try { var rs = await navigator.serviceWorker.getRegistrations(); for (var r of rs) await r.unregister(); } catch (e) {}
  location.reload();
})();"#,
    );
}

/// Pinch-zooming the page used to scale the app bar, drawer and bottom bar along with the biodata.
/// The shell stays fixed; the preview has its own zoom buttons.
pub fn lock_zoom() {
    let _ = document::eval(
        r#"
var c = "width=device-width, initial-scale=1, maximum-scale=1, minimum-scale=1, user-scalable=no, viewport-fit=cover";
var ms = document.querySelectorAll('meta[name="viewport"]');
if (ms.length === 0) { var m = document.createElement("meta"); m.name = "viewport"; m.content = c; document.head.appendChild(m); }
else { ms.forEach(function (m) { m.setAttribute("content", c); }); }
document.documentElement.style.touchAction = "pan-x pan-y";
"#,
    );
}

/// Applies the colour theme: "light", "dark" or "auto" (follows the phone / browser setting) and remembers it.
pub fn apply_theme(mode: &str, remember: bool) {
    if remember {
        ls_set("vivah_theme", mode);
    }
    let js = r##"var m = await dioxus.recv();
var h = document.documentElement;
function set() {
  var dark = m === "dark" || (m !== "light" && window.matchMedia && matchMedia("(prefers-color-scheme: dark)").matches);
  h.setAttribute("data-theme", dark ? "dark" : "light");
  var t = document.querySelector('meta[name="theme-color"]'); if (t) t.setAttribute("content", dark ? "#3a1219" : "#7a1f1f");
}
set();
if (window.__vbThemeMq) { try { window.__vbThemeMq.removeEventListener("change", window.__vbThemeFn); } catch (e) {} }
if (m === "auto" && window.matchMedia) { window.__vbThemeMq = matchMedia("(prefers-color-scheme: dark)"); window.__vbThemeFn = set; window.__vbThemeMq.addEventListener("change", set); }"##;
    let ev = document::eval(js);
    let _ = ev.send(mode.to_string());
}

/// Home-screen shortcut waiting to be handled (Android): "new", "saved", "share" or None.
pub async fn launch_action() -> Option<String> {
    android_call("launchAction", "[]").await
}

/// Milliseconds since 1970 (browser clock).
pub async fn now_ms() -> i64 {
    text("dioxus.send(String(Date.now()));", vec![]).await.and_then(|v| v.parse().ok()).unwrap_or(0)
}

#[cfg(test)]
mod saved_tests {
    use super::*;

    #[test]
    fn bridge_reply_is_split_into_message_and_address() {
        let m = note_saved("Saved to Downloads/Vivah Biodata/A.pdf\u{1}content://media/external/downloads/42".into());
        assert_eq!(m, "Saved to Downloads/Vivah Biodata/A.pdf");
        let s = take_saved().expect("details remembered");
        assert_eq!(s.place, "Downloads/Vivah Biodata/A.pdf");
        assert_eq!(s.uri, "content://media/external/downloads/42");
        assert!(take_saved().is_none(), "only once");
        // a plain reply (browser / error) leaves nothing behind
        assert_eq!(note_saved("Downloaded x.pdf".into()), "Downloaded x.pdf");
        assert!(take_saved().is_none());
    }
}
