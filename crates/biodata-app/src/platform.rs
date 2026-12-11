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

pub fn download(name: &str, mime: &str, text: String) {
    let ev = document::eval(
        r#"
var name = await dioxus.recv(); var mime = await dioxus.recv(); var text = await dioxus.recv();
var blob = new Blob([text], { type: mime });
var a = document.createElement("a");
a.href = URL.createObjectURL(blob); a.download = name;
document.body.appendChild(a); a.click(); a.remove();
"#,
    );
    let _ = ev.send(name.to_string());
    let _ = ev.send(mime.to_string());
    let _ = ev.send(text);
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

/// Opens the print dialog for the preview. `false` when the host has no print support.
pub async fn print() -> bool {
    flag(
        r#"
try {
  var f = document.getElementById("preview");
  if (f && f.contentWindow && typeof f.contentWindow.print === "function") {
    f.contentWindow.focus(); f.contentWindow.print(); dioxus.send("ok");
  } else { dioxus.send("no"); }
} catch (e) { dioxus.send("no"); }
"#,
        vec![],
    )
    .await
}

pub async fn copy_text(text: String) -> bool {
    flag(
        r#"
var t = await dioxus.recv();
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
        r#"var u = await dioxus.recv(); try { var w = window.open(u, "_blank"); dioxus.send(w ? "ok" : "no"); } catch (e) { dioxus.send("no"); }"#,
        vec![url],
    )
    .await
}

/// System share sheet where the webview offers one (most phones, Safari, Edge).
pub async fn share(title: String, text: String) -> bool {
    flag(
        r#"
var t = await dioxus.recv(); var x = await dioxus.recv();
try {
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
