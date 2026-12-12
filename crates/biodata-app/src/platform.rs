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
  dioxus.send(r.indexOf("ok:") === 0 ? "Saved to " + r.slice(3) : "Couldn't save the file.");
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
    ev.recv::<String>().await.unwrap_or_else(|_| "Couldn't save the file.".into())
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
  dioxus.send(r.indexOf("ok:") === 0 ? "Saved to " + r.slice(3) : "Couldn't save the file.");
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
    ev.recv::<String>().await.unwrap_or_else(|_| "Couldn't save the file.".into())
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
