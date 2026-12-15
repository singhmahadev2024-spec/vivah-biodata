//! The public marketing website: editable pages made of modules, rendered to plain HTML (no scripts).
//!
//! Everything an admin types is escaped; URLs are limited to http(s), mailto, tel, "/" and "#".
//! The module catalogue below is the single source of truth: it drives validation, rendering and the
//! form the admin panel builds for editing.

use serde_json::{json, Map, Value};

// ───────────────────────── module catalogue ─────────────────────────

#[derive(Clone, Copy)]
pub enum K {
    /// Short text.
    T,
    /// Long text (blank line = new paragraph, "- " = bullet, "## " = sub-heading, **bold**, [text](url)).
    L,
    /// Link.
    U,
    /// Image address (https://…, /…, or a small data: image).
    I,
    /// Yes / no.
    B,
    /// A list of items, each with the given fields.
    List(&'static [F]),
}

#[derive(Clone, Copy)]
pub struct F {
    pub k: &'static str,
    pub label: &'static str,
    pub kind: K,
}

pub struct M {
    pub t: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub fields: &'static [F],
}

const fn f(k: &'static str, label: &'static str, kind: K) -> F {
    F { k, label, kind }
}

const HEAD: [F; 2] = [f("title", "Heading", K::T), f("subtitle", "Sub-heading", K::T)];

pub const MODULES: &[M] = &[
    M { t: "hero", name: "Hero (top banner)", help: "The big opening section with two buttons.", fields: &[
        f("eyebrow", "Small line above", K::T), f("title", "Headline", K::T), f("subtitle", "Sub-headline", K::L),
        f("primary_label", "Main button text", K::T), f("primary_url", "Main button link", K::U),
        f("secondary_label", "Second button text", K::T), f("secondary_url", "Second button link", K::U),
        f("note", "Small note under buttons", K::T), f("image", "Picture (optional – a sample biodata card is drawn if empty)", K::I),
    ] },
    M { t: "stats", name: "Numbers strip", help: "Three or four headline numbers.", fields: &[
        f("items", "Numbers", K::List(&[f("value", "Number", K::T), f("label", "Label", K::T)])),
    ] },
    M { t: "features", name: "Features grid", help: "Cards with an icon, title and text.", fields: &[
        HEAD[0], HEAD[1],
        f("items", "Features", K::List(&[f("icon", "Icon (emoji)", K::T), f("title", "Title", K::T), f("text", "Text", K::L)])),
    ] },
    M { t: "steps", name: "How it works (steps)", help: "Numbered steps.", fields: &[
        HEAD[0], HEAD[1],
        f("items", "Steps", K::List(&[f("title", "Title", K::T), f("text", "Text", K::L)])),
    ] },
    M { t: "gallery", name: "Gallery (templates, screenshots)", help: "Pictures with captions.", fields: &[
        HEAD[0], HEAD[1],
        f("items", "Pictures", K::List(&[f("image", "Picture", K::I), f("title", "Title", K::T), f("text", "Caption", K::T)])),
    ] },
    M { t: "testimonials", name: "Testimonials", help: "Only add real quotes from real users.", fields: &[
        f("title", "Heading", K::T),
        f("items", "Quotes", K::List(&[f("quote", "Quote", K::L), f("name", "Name", K::T), f("role", "Role / city", K::T)])),
    ] },
    M { t: "pricing", name: "Pricing / plans", help: "One or more plans.", fields: &[
        HEAD[0], HEAD[1],
        f("items", "Plans", K::List(&[f("name", "Plan name", K::T), f("price", "Price (e.g. ₹0)", K::T), f("period", "Period (e.g. forever)", K::T),
            f("features", "Features (one per line)", K::L), f("cta_label", "Button text", K::T), f("cta_url", "Button link", K::U), f("highlight", "Highlight this plan", K::B)])),
    ] },
    M { t: "faq", name: "FAQ", help: "Questions and answers that open and close.", fields: &[
        f("title", "Heading", K::T),
        f("items", "Questions", K::List(&[f("q", "Question", K::T), f("a", "Answer", K::L)])),
    ] },
    M { t: "download", name: "Download buttons", help: "Android, Windows, Mac, Linux and web links from Site settings.", fields: &[HEAD[0], HEAD[1]] },
    M { t: "text", name: "Text section", help: "Headings, paragraphs, lists – good for policies and about pages.", fields: &[
        f("title", "Heading", K::T), f("body", "Text", K::L),
    ] },
    M { t: "cta", name: "Call to action banner", help: "A coloured banner with one button.", fields: &[
        f("title", "Heading", K::T), f("subtitle", "Sub-heading", K::T), f("label", "Button text", K::T), f("url", "Button link", K::U),
    ] },
    M { t: "contact", name: "Contact", help: "Email / WhatsApp / address (falls back to Site settings).", fields: &[
        HEAD[0], HEAD[1], f("email", "Email", K::T), f("whatsapp", "WhatsApp number (with country code)", K::T), f("address", "Address", K::L),
    ] },
    M { t: "video", name: "YouTube video", help: "Paste a YouTube video id (the part after v=).", fields: &[
        f("title", "Heading", K::T), f("youtube_id", "YouTube video id", K::T),
    ] },
];

fn kind_name(k: &K) -> &'static str {
    match k {
        K::T => "text",
        K::L => "long",
        K::U => "url",
        K::I => "image",
        K::B => "bool",
        K::List(_) => "list",
    }
}

fn fields_json(fs: &[F]) -> Value {
    Value::Array(
        fs.iter()
            .map(|x| {
                let mut o = json!({ "k": x.k, "label": x.label, "kind": kind_name(&x.kind) });
                if let K::List(inner) = &x.kind {
                    o["of"] = fields_json(inner);
                }
                o
            })
            .collect(),
    )
}

/// The catalogue as JSON, for the admin panel's editor.
pub fn schema_json() -> Value {
    Value::Array(MODULES.iter().map(|m| json!({ "t": m.t, "name": m.name, "help": m.help, "fields": fields_json(m.fields) })).collect())
}

// ───────────────────────── cleaning input ─────────────────────────

pub fn text(s: &str, max: usize) -> String {
    s.chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect::<String>().trim().to_string()
}

pub fn clean_url(s: &str) -> String {
    let s = s.trim();
    let ok = s.starts_with("https://")
        || s.starts_with("http://")
        || s.starts_with("mailto:")
        || s.starts_with("tel:")
        || s.starts_with('#')
        || (s.starts_with('/') && !s.starts_with("//"));
    if ok && s.len() <= 500 && !s.contains(['"', '<', '>', ' ', '\n', '\'']) {
        s.to_string()
    } else {
        String::new()
    }
}

fn clean_img(s: &str) -> String {
    let s = s.trim();
    if s.starts_with("data:image/png;base64,") || s.starts_with("data:image/jpeg;base64,") || s.starts_with("data:image/webp;base64,") {
        return if s.len() <= 250_000 && s.chars().all(|c| c.is_ascii_alphanumeric() || "+/=:;,-".contains(c) || c == '.') { s.to_string() } else { String::new() };
    }
    if s.starts_with("https://") || (s.starts_with('/') && !s.starts_with("//")) {
        return clean_url(s);
    }
    String::new()
}

fn clean_fields(src: &Value, fs: &[F]) -> Value {
    let mut out = Map::new();
    for x in fs {
        let v = src.get(x.k);
        match &x.kind {
            K::T => {
                out.insert(x.k.into(), Value::String(text(v.and_then(Value::as_str).unwrap_or(""), 200)));
            }
            K::L => {
                out.insert(x.k.into(), Value::String(text(v.and_then(Value::as_str).unwrap_or(""), 6000)));
            }
            K::U => {
                out.insert(x.k.into(), Value::String(clean_url(v.and_then(Value::as_str).unwrap_or(""))));
            }
            K::I => {
                out.insert(x.k.into(), Value::String(clean_img(v.and_then(Value::as_str).unwrap_or(""))));
            }
            K::B => {
                out.insert(x.k.into(), Value::Bool(v.and_then(Value::as_bool).unwrap_or(false)));
            }
            K::List(inner) => {
                let items: Vec<Value> = v.and_then(Value::as_array).map(|a| a.iter().take(24).map(|i| clean_fields(i, inner)).collect()).unwrap_or_default();
                out.insert(x.k.into(), Value::Array(items));
            }
        }
    }
    Value::Object(out)
}

/// Keeps only known module types and fields, with sizes limited. At most 40 modules.
pub fn clean_modules(v: &Value) -> Value {
    let mut out = vec![];
    for m in v.as_array().map(|a| a.as_slice()).unwrap_or(&[]).iter().take(40) {
        let t = m.get("type").and_then(Value::as_str).unwrap_or("");
        if let Some(def) = MODULES.iter().find(|d| d.t == t) {
            let mut o = clean_fields(m, def.fields);
            o["type"] = Value::String(t.into());
            o["hidden"] = Value::Bool(m.get("hidden").and_then(Value::as_bool).unwrap_or(false));
            out.push(o);
        }
    }
    Value::Array(out)
}

pub fn clean_slug(s: &str) -> String {
    let s: String = s.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else if c == ' ' || c == '_' { '-' } else { '\0' }).filter(|c| *c != '\0').collect();
    s.trim_matches('-').chars().take(60).collect()
}

pub const RESERVED: &[&str] = &["admin", "api", "healthz", "sitemap.xml", "robots.txt", "assets", "static", "preview", "admin.js", "site-admin.js", "favicon.ico"];

// ───────────────────────── settings ─────────────────────────

pub fn default_settings() -> Value {
    json!({
        "site_name": "Vivah Biodata Maker",
        "tagline": "Free, private, professional matrimonial biodata",
        "logo": "🪔",
        "primary": "#7a1f2e",
        "accent": "#c99a2e",
        "font": "sans",
        "site_url": "",
        "app_url": "https://singhmahadev2024-spec.github.io/vivah-biodata/",
        "download_url": "https://singhmahadev2024-spec.github.io/vivah-biodata/download.html",
        "apk_url": "https://github.com/singhmahadev2024-spec/vivah-biodata/releases/latest/download/Vivah-Biodata.apk",
        "releases_url": "https://github.com/singhmahadev2024-spec/vivah-biodata/releases/latest",
        "github_url": "https://github.com/singhmahadev2024-spec/vivah-biodata",
        "email": "",
        "whatsapp": "",
        "header_cta_label": "Open the app",
        "header_cta_url": "",
        "footer_text": "Free and open source. Your biodata never leaves your device.",
        "nav_links": [],
        "socials": [],
        "announcement_on": false,
        "announcement_text": "",
        "announcement_url": "",
        "seo_title_suffix": " | Vivah Biodata Maker",
        "seo_og_image": "",
        "seo_robots_index": true,
        "seo_favicon": ""
    })
}

fn color(s: &str, dflt: &str) -> String {
    let s = s.trim();
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) { s.to_string() } else { dflt.to_string() }
}

/// Validates settings coming from the admin panel (unknown keys are dropped).
pub fn clean_settings(v: &Value) -> Value {
    let d = default_settings();
    let mut o = Map::new();
    let g = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("");
    for (k, max) in [("site_name", 60), ("tagline", 160), ("logo", 8), ("email", 120), ("whatsapp", 20), ("header_cta_label", 30), ("footer_text", 300), ("announcement_text", 200), ("seo_title_suffix", 60)] {
        o.insert(k.into(), Value::String(text(g(k), max)));
    }
    for k in ["site_url", "app_url", "download_url", "apk_url", "releases_url", "github_url", "header_cta_url", "announcement_url"] {
        o.insert(k.into(), Value::String(clean_url(g(k))));
    }
    for k in ["seo_og_image", "seo_favicon"] {
        o.insert(k.into(), Value::String(clean_img(g(k))));
    }
    o.insert("primary".into(), Value::String(color(g("primary"), "#7a1f2e")));
    o.insert("accent".into(), Value::String(color(g("accent"), "#c99a2e")));
    o.insert("font".into(), Value::String(if g("font") == "serif" { "serif".into() } else { "sans".into() }));
    o.insert("announcement_on".into(), Value::Bool(v.get("announcement_on").and_then(Value::as_bool).unwrap_or(false)));
    o.insert("seo_robots_index".into(), Value::Bool(v.get("seo_robots_index").and_then(Value::as_bool).unwrap_or(true)));
    for k in ["nav_links", "socials"] {
        let items: Vec<Value> = v
            .get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .take(12)
                    .map(|i| json!({ "label": text(i.get("label").and_then(Value::as_str).unwrap_or(""), 30), "url": clean_url(i.get("url").and_then(Value::as_str).unwrap_or("")) }))
                    .filter(|i| !i["label"].as_str().unwrap_or("").is_empty() && !i["url"].as_str().unwrap_or("").is_empty())
                    .collect()
            })
            .unwrap_or_default();
        o.insert(k.into(), Value::Array(items));
    }
    let mut merged = d;
    for (k, val) in o {
        merged[k] = val;
    }
    merged
}

/// Stored settings laid over the defaults.
pub fn merge_settings(stored: Option<&str>) -> Value {
    let mut d = default_settings();
    if let Some(Value::Object(m)) = stored.and_then(|s| serde_json::from_str::<Value>(s).ok()) {
        for (k, v) in m {
            if d.get(&k).is_some() {
                d[k] = v;
            }
        }
    }
    d
}

// ───────────────────────── rendering ─────────────────────────

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(c),
        }
    }
    o
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn items<'a>(v: &'a Value, k: &str) -> Vec<&'a Value> {
    v.get(k).and_then(Value::as_array).map(|a| a.iter().collect()).unwrap_or_default()
}

/// Inline text: escapes everything, then supports **bold** and [text](https://…).
fn inline(src: &str) -> String {
    let e = esc(src);
    let mut out = String::new();
    let mut rest = e.as_str();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("**") {
            if let Some(end) = r.find("**") {
                out.push_str("<strong>");
                out.push_str(&r[..end]);
                out.push_str("</strong>");
                rest = &r[end + 2..];
                continue;
            }
        }
        if rest.starts_with('[') {
            if let Some(mid) = rest.find("](") {
                if let Some(end) = rest[mid..].find(')') {
                    let label = &rest[1..mid];
                    let url = &rest[mid + 2..mid + end];
                    let clean = clean_url(&url.replace("&amp;", "&"));
                    if !clean.is_empty() && !label.contains('[') {
                        out.push_str(&format!("<a href=\"{}\">{}</a>", esc(&clean), label));
                        rest = &rest[mid + end + 1..];
                        continue;
                    }
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        out.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    out
}

/// Long text → paragraphs, bullet lists and sub-headings.
fn rich(src: &str) -> String {
    let mut out = String::new();
    for block in src.replace("\r\n", "\n").split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let lines: Vec<&str> = block.lines().collect();
        if lines.iter().all(|l| l.trim_start().starts_with("- ")) {
            out.push_str("<ul>");
            for l in lines {
                out.push_str(&format!("<li>{}</li>", inline(l.trim_start().trim_start_matches("- "))));
            }
            out.push_str("</ul>");
        } else if let Some(h) = block.strip_prefix("## ") {
            out.push_str(&format!("<h3>{}</h3>", inline(h.lines().next().unwrap_or(""))));
            let tail: Vec<&str> = h.lines().skip(1).collect();
            if !tail.is_empty() {
                out.push_str(&format!("<p>{}</p>", inline(&tail.join("\n")).replace('\n', "<br>")));
            }
        } else {
            out.push_str(&format!("<p>{}</p>", inline(block).replace('\n', "<br>")));
        }
    }
    out
}

fn head(m: &Value) -> String {
    let (t, st) = (s(m, "title"), s(m, "subtitle"));
    let mut o = String::new();
    if !t.is_empty() {
        o.push_str(&format!("<h2>{}</h2>", inline(t)));
    }
    if !st.is_empty() {
        o.push_str(&format!("<p class=\"lead\">{}</p>", inline(st)));
    }
    if o.is_empty() { o } else { format!("<div class=\"head\">{o}</div>") }
}

fn button(label: &str, url: &str, class: &str) -> String {
    let u = clean_url(url);
    if label.is_empty() || u.is_empty() { String::new() } else { format!("<a class=\"btn {class}\" href=\"{}\">{}</a>", esc(&u), esc(label)) }
}

fn render_module(m: &Value, st: &Value, idx: usize) -> String {
    let t = s(m, "type");
    let alt = if idx % 2 == 1 { " alt" } else { "" };
    match t {
        "hero" => {
            let image = s(m, "image");
            let visual = if image.is_empty() {
                format!(
                    "<div class=\"paper\" aria-hidden=\"true\"><div class=\"inv\">॥ श्री गणेशाय नमः ॥</div><div class=\"logo\">{}</div><div class=\"ln w60\"></div><div class=\"row\"><i></i><b></b></div><div class=\"row\"><i></i><b></b></div><div class=\"row\"><i></i><b></b></div><div class=\"ln w40\"></div><div class=\"row\"><i></i><b></b></div><div class=\"row\"><i></i><b></b></div></div>",
                    esc(s(st, "logo"))
                )
            } else {
                format!("<img class=\"shot\" src=\"{}\" alt=\"\" loading=\"eager\">", esc(image))
            };
            format!(
                "<section class=\"hero\"><div class=\"wrap two\"><div>{}<h1>{}</h1><p class=\"lead\">{}</p><div class=\"btns\">{}{}</div>{}</div><div class=\"vis\">{visual}</div></div></section>",
                if s(m, "eyebrow").is_empty() { String::new() } else { format!("<p class=\"eyebrow\">{}</p>", esc(s(m, "eyebrow"))) },
                inline(s(m, "title")),
                inline(s(m, "subtitle")).replace('\n', "<br>"),
                button(s(m, "primary_label"), s(m, "primary_url"), "pri"),
                button(s(m, "secondary_label"), s(m, "secondary_url"), "ghost"),
                if s(m, "note").is_empty() { String::new() } else { format!("<p class=\"note\">{}</p>", esc(s(m, "note"))) },
            )
        }
        "stats" => {
            let cells: String = items(m, "items").iter().map(|i| format!("<div><b>{}</b><span>{}</span></div>", esc(s(i, "value")), esc(s(i, "label")))).collect();
            format!("<section class=\"stats\"><div class=\"wrap\">{cells}</div></section>")
        }
        "features" => {
            let cards: String = items(m, "items")
                .iter()
                .map(|i| format!("<article class=\"card\"><div class=\"ic\">{}</div><h3>{}</h3><div class=\"txt\">{}</div></article>", esc(s(i, "icon")), esc(s(i, "title")), rich(s(i, "text"))))
                .collect();
            format!("<section class=\"sec{alt}\" id=\"features\"><div class=\"wrap\">{}<div class=\"grid\">{cards}</div></div></section>", head(m))
        }
        "steps" => {
            let li: String = items(m, "items")
                .iter()
                .enumerate()
                .map(|(n, i)| format!("<li><span class=\"num\">{}</span><div><h3>{}</h3><div class=\"txt\">{}</div></div></li>", n + 1, esc(s(i, "title")), rich(s(i, "text"))))
                .collect();
            format!("<section class=\"sec{alt}\" id=\"how\"><div class=\"wrap\">{}<ol class=\"steps\">{li}</ol></div></section>", head(m))
        }
        "gallery" => {
            let figs: String = items(m, "items")
                .iter()
                .map(|i| {
                    let img = s(i, "image");
                    format!(
                        "<figure class=\"card fig\">{}<figcaption><b>{}</b><span>{}</span></figcaption></figure>",
                        if img.is_empty() { String::new() } else { format!("<img src=\"{}\" alt=\"{}\" loading=\"lazy\">", esc(img), esc(s(i, "title"))) },
                        esc(s(i, "title")),
                        esc(s(i, "text"))
                    )
                })
                .collect();
            format!("<section class=\"sec{alt}\"><div class=\"wrap\">{}<div class=\"grid g3\">{figs}</div></div></section>", head(m))
        }
        "testimonials" => {
            let qs: String = items(m, "items")
                .iter()
                .map(|i| format!("<blockquote class=\"card\"><div class=\"txt\">{}</div><footer><b>{}</b> <span>{}</span></footer></blockquote>", rich(s(i, "quote")), esc(s(i, "name")), esc(s(i, "role"))))
                .collect();
            format!("<section class=\"sec{alt}\"><div class=\"wrap\">{}<div class=\"grid\">{qs}</div></div></section>", head(m))
        }
        "pricing" => {
            let plans: String = items(m, "items")
                .iter()
                .map(|i| {
                    let feats: String = s(i, "features").lines().filter(|l| !l.trim().is_empty()).map(|l| format!("<li>{}</li>", inline(l.trim()))).collect();
                    let hl = i.get("highlight").and_then(Value::as_bool).unwrap_or(false);
                    format!(
                        "<article class=\"card plan{}\"><h3>{}</h3><p class=\"price\"><b>{}</b> <span>{}</span></p><ul>{feats}</ul>{}</article>",
                        if hl { " hl" } else { "" },
                        esc(s(i, "name")),
                        esc(s(i, "price")),
                        esc(s(i, "period")),
                        button(s(i, "cta_label"), s(i, "cta_url"), if hl { "pri" } else { "ghost dark" })
                    )
                })
                .collect();
            format!("<section class=\"sec{alt}\" id=\"pricing\"><div class=\"wrap\">{}<div class=\"grid\">{plans}</div></div></section>", head(m))
        }
        "faq" => {
            let qs: String = items(m, "items")
                .iter()
                .map(|i| format!("<details><summary>{}</summary><div class=\"txt\">{}</div></details>", esc(s(i, "q")), rich(s(i, "a"))))
                .collect();
            format!("<section class=\"sec{alt}\" id=\"faq\"><div class=\"wrap narrow\">{}<div class=\"faq\">{qs}</div></div></section>", head(m))
        }
        "download" => {
            let link = |k: &str| clean_url(s(st, k));
            let (apk, rel, app) = (link("apk_url"), link("releases_url"), link("app_url"));
            let mut cards = String::new();
            for (ic, name, sub, url) in [
                ("🤖", "Android", "One APK for every phone", apk.clone()),
                ("🪟", "Windows", "Installer (.exe)", rel.clone()),
                ("🍎", "macOS", "Disk image (.dmg)", rel.clone()),
                ("🐧", "Linux", "AppImage", rel.clone()),
                ("🌐", "Web", "Nothing to install", app.clone()),
            ] {
                if !url.is_empty() {
                    cards.push_str(&format!("<a class=\"card dl\" href=\"{}\"><span class=\"ic\">{ic}</span><b>{name}</b><span>{sub}</span></a>", esc(&url)));
                }
            }
            let share = clean_url(s(st, "download_url"));
            format!(
                "<section class=\"sec{alt}\" id=\"download\"><div class=\"wrap\">{}<div class=\"grid g5\">{cards}</div>{}</div></section>",
                head(m),
                if share.is_empty() { String::new() } else { format!("<p class=\"center note\">Share this link: <a href=\"{0}\">{0}</a></p>", esc(&share)) }
            )
        }
        "text" => format!("<section class=\"sec{alt}\"><div class=\"wrap narrow\">{}<div class=\"txt prose\">{}</div></div></section>", if s(m, "title").is_empty() { String::new() } else { format!("<h2>{}</h2>", esc(s(m, "title"))) }, rich(s(m, "body"))),
        "cta" => format!(
            "<section class=\"cta\"><div class=\"wrap center\"><h2>{}</h2><p class=\"lead\">{}</p>{}</div></section>",
            esc(s(m, "title")),
            esc(s(m, "subtitle")),
            button(s(m, "label"), s(m, "url"), "gold")
        ),
        "contact" => {
            let email = if s(m, "email").is_empty() { s(st, "email") } else { s(m, "email") };
            let wa = if s(m, "whatsapp").is_empty() { s(st, "whatsapp") } else { s(m, "whatsapp") };
            let wa_digits: String = wa.chars().filter(char::is_ascii_digit).collect();
            let mut c = String::new();
            if !email.is_empty() && email.contains('@') && !email.contains(['"', '<', '>', ' ']) {
                c.push_str(&format!("<a class=\"card dl\" href=\"mailto:{0}\"><span class=\"ic\">✉️</span><b>Email</b><span>{0}</span></a>", esc(email)));
            }
            if wa_digits.len() >= 8 {
                c.push_str(&format!("<a class=\"card dl\" href=\"https://wa.me/{wa_digits}\"><span class=\"ic\">💬</span><b>WhatsApp</b><span>+{wa_digits}</span></a>"));
            }
            if !s(m, "address").is_empty() {
                c.push_str(&format!("<div class=\"card dl\"><span class=\"ic\">📍</span><b>Address</b><div class=\"txt\">{}</div></div>", rich(s(m, "address"))));
            }
            if c.is_empty() {
                c.push_str("<p class=\"center note\">Contact details have not been added yet.</p>");
            }
            format!("<section class=\"sec{alt}\" id=\"contact\"><div class=\"wrap narrow\">{}<div class=\"grid g2\">{c}</div></div></section>", head(m))
        }
        "video" => {
            let id: String = s(m, "youtube_id").chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').take(20).collect();
            if id.is_empty() {
                String::new()
            } else {
                format!(
                    "<section class=\"sec{alt}\"><div class=\"wrap narrow\">{}<div class=\"video\"><iframe src=\"https://www.youtube-nocookie.com/embed/{id}\" title=\"{}\" loading=\"lazy\" allowfullscreen referrerpolicy=\"strict-origin-when-cross-origin\"></iframe></div></div></section>",
                    if s(m, "title").is_empty() { String::new() } else { format!("<h2>{}</h2>", esc(s(m, "title"))) },
                    esc(s(m, "title"))
                )
            }
        }
        _ => String::new(),
    }
}

const CSS: &str = "*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;font:16px/1.6 var(--font);color:var(--ink);background:var(--bg)}a{color:var(--primary)}img{max-width:100%;height:auto}\
:root{--ink:#2a1a14;--muted:#6f5f55;--bg:#fffaf1;--alt:#f6eddc;--card:#fff;--line:#eadfc9}\
@media(prefers-color-scheme:dark){:root{--ink:#f4e9d8;--muted:#c4b49f;--bg:#1b1114;--alt:#24161a;--card:#2b1b20;--line:#42292f}a{color:var(--accent)}}\
.wrap{max-width:1080px;margin:0 auto;padding:0 20px}.narrow{max-width:760px}.center{text-align:center}\
.announce{background:var(--accent);color:#2a1a00;text-align:center;padding:8px 16px;font-size:14px}.announce a{color:inherit;font-weight:700}\
header.top{position:sticky;top:0;z-index:20;background:var(--primary);color:#fff4d8;border-bottom:3px solid var(--accent)}header.top .wrap{display:flex;align-items:center;gap:14px;min-height:60px}\
.brand{display:flex;align-items:center;gap:10px;font-weight:700;font-size:18px;color:#fff4d8;text-decoration:none;margin-right:auto}.brand .lg{font-size:26px}\
nav.main{display:flex;gap:4px;align-items:center}nav.main a{color:#fff4d8;text-decoration:none;padding:8px 12px;border-radius:8px;font-size:15px}nav.main a:hover,nav.main a.on{background:#ffffff22}\
#mt{display:none}.burger{display:none;cursor:pointer;font-size:26px;padding:4px 8px}\
.btn{display:inline-block;padding:12px 22px;border-radius:12px;text-decoration:none;font-weight:700;border:2px solid transparent;margin:4px 8px 4px 0}\
.btn.pri{background:var(--primary);color:#fff}.btn.gold{background:var(--accent);color:#2a1a00}.btn.ghost{border-color:currentColor;color:inherit}.btn.ghost.dark{color:var(--primary)}\
@media(prefers-color-scheme:dark){.btn.pri{background:var(--accent);color:#2a1a00}.btn.ghost.dark{color:var(--accent)}}\
header.top .btn{padding:8px 16px;margin:0;background:var(--accent);color:#2a1a00}\
.hero{background:linear-gradient(135deg,var(--primary),color-mix(in srgb,var(--primary) 60%,#000));color:#fff4d8;padding:64px 0 72px}.hero .btn.pri{background:var(--accent);color:#2a1a00}.hero .btn.ghost{color:#fff4d8}\
.two{display:grid;grid-template-columns:1.15fr .85fr;gap:40px;align-items:center}.hero h1{font-size:clamp(30px,5vw,50px);line-height:1.15;margin:8px 0 14px}.hero .lead{font-size:19px;opacity:.95}.eyebrow{margin:0;text-transform:uppercase;letter-spacing:.12em;font-size:13px;color:var(--accent);font-weight:700}.note{font-size:14px;opacity:.85}\
.vis{display:flex;justify-content:center}.shot{border-radius:18px;box-shadow:0 18px 50px #0006}\
.paper{width:min(320px,100%);background:#fffaf0;border:6px double #c99a2e;border-radius:6px;padding:22px 24px;color:#7a1f2e;box-shadow:0 22px 50px #0007;transform:rotate(2deg)}.paper .inv{text-align:center;font-weight:700;font-size:15px}.paper .logo{text-align:center;font-size:34px;margin:6px 0}.paper .ln{height:8px;border-radius:4px;background:#7a1f2e;margin:10px auto}.w60{width:60%}.w40{width:40%}.paper .row{display:flex;gap:12px;margin:10px 0}.paper .row i{flex:0 0 34%;height:7px;background:#c99a2e;border-radius:4px}.paper .row b{flex:1;height:7px;background:#e4d4b4;border-radius:4px}\
.stats{background:var(--card);border-bottom:1px solid var(--line)}.stats .wrap{display:flex;flex-wrap:wrap;justify-content:space-around;gap:10px;padding-top:22px;padding-bottom:22px}.stats div{text-align:center;min-width:130px}.stats b{display:block;font-size:30px;color:var(--primary)}.stats span{color:var(--muted);font-size:14px}\
@media(prefers-color-scheme:dark){.stats b{color:var(--accent)}}\
.sec{padding:64px 0}.sec.alt{background:var(--alt)}.head{text-align:center;max-width:680px;margin:0 auto 34px}.head h2,.sec h2{font-size:clamp(25px,3.6vw,34px);margin:0 0 8px;color:var(--primary)}@media(prefers-color-scheme:dark){.head h2,.sec h2{color:var(--accent)}}.lead{color:var(--muted);font-size:18px;margin:0}.hero .lead{color:inherit}\
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:18px}.g3{grid-template-columns:repeat(auto-fit,minmax(220px,1fr))}.g2{grid-template-columns:repeat(auto-fit,minmax(240px,1fr))}.g5{grid-template-columns:repeat(auto-fit,minmax(170px,1fr))}\
.card{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:22px;margin:0}.card h3{margin:8px 0 6px;font-size:18px}.card .ic{font-size:30px}.txt p{margin:.4em 0}.txt ul{margin:.4em 0;padding-left:20px}.txt h3{margin:1em 0 .2em}\
.fig{padding:0;overflow:hidden}.fig img{display:block;width:100%;aspect-ratio:3/4;object-fit:cover;background:var(--alt)}.fig figcaption{padding:12px 16px}.fig figcaption span{display:block;color:var(--muted);font-size:14px}\
.steps{list-style:none;margin:0;padding:0;display:grid;gap:16px;max-width:760px;margin:auto}.steps li{display:flex;gap:16px;align-items:flex-start}.num{flex:0 0 42px;height:42px;border-radius:50%;background:var(--primary);color:#fff;display:flex;align-items:center;justify-content:center;font-weight:700}.steps h3{margin:2px 0 2px}\
@media(prefers-color-scheme:dark){.num{background:var(--accent);color:#2a1a00}}\
.plan.hl{border:2px solid var(--accent);box-shadow:0 10px 30px #0002}.price b{font-size:34px;color:var(--primary)}.price span{color:var(--muted)}.plan ul{padding-left:20px}\
@media(prefers-color-scheme:dark){.price b{color:var(--accent)}}\
details{background:var(--card);border:1px solid var(--line);border-radius:12px;padding:14px 18px;margin:10px 0}summary{cursor:pointer;font-weight:700}details[open] summary{margin-bottom:6px}\
a.dl{display:flex;flex-direction:column;gap:4px;text-decoration:none;color:var(--ink);align-items:flex-start}a.dl:hover{border-color:var(--accent)}a.dl span:last-child{color:var(--muted);font-size:14px}div.dl{display:flex;flex-direction:column;gap:4px}\
.cta{background:var(--primary);color:#fff4d8;padding:56px 0}.cta h2{color:#fff4d8;margin:0 0 6px;font-size:30px}.cta .lead{color:#fff4d8;opacity:.9;margin-bottom:18px}\
.prose h3{color:var(--primary)}blockquote.card{margin:0}blockquote footer{margin-top:10px;color:var(--muted);font-size:14px}.video{position:relative;padding-top:56.25%;border-radius:14px;overflow:hidden}.video iframe{position:absolute;inset:0;width:100%;height:100%;border:0}\
footer.bot{background:#1d1013;color:#e9dcc3;padding:36px 0 28px;font-size:14px}footer.bot a{color:#f3d58a}footer.bot .links{display:flex;flex-wrap:wrap;gap:6px 18px;margin-bottom:12px}\
@media(max-width:820px){.two{grid-template-columns:1fr}.vis{order:-1}.paper{transform:none;width:240px}.burger{display:block;margin-left:auto}.brand{margin-right:0}nav.main{display:none;position:absolute;left:0;right:0;top:100%;background:var(--primary);flex-direction:column;align-items:stretch;padding:8px 14px 14px;border-bottom:3px solid var(--accent)}#mt:checked~nav.main{display:flex}header.top .wrap{position:relative}header.top .btn{display:none}.sec{padding:44px 0}.hero{padding:40px 0 48px}}";

fn font_stack(st: &Value) -> &'static str {
    if s(st, "font") == "serif" {
        "Georgia,'Noto Serif Devanagari','Times New Roman',serif"
    } else {
        "system-ui,-apple-system,'Segoe UI',Roboto,'Noto Sans Devanagari',Arial,sans-serif"
    }
}

/// Where a request for the site came from, for absolute links (sitemap, canonical).
pub fn base_url(st: &Value, host: &str, proto: &str) -> String {
    let u = s(st, "site_url").trim_end_matches('/');
    if !u.is_empty() { u.to_string() } else if host.is_empty() { String::new() } else { format!("{proto}://{host}") }
}

pub struct Ctx<'a> {
    pub settings: &'a Value,
    /// Published pages with `in_nav`, in order: (slug, title).
    pub nav: Vec<(String, String)>,
    pub base: String,
    pub preview: bool,
}

pub fn render_page(page: &Value, cx: &Ctx) -> String {
    let st = cx.settings;
    let slug = s(page, "slug");
    let is_home = slug == "home";
    let name = s(st, "site_name");
    let title = if is_home { format!("{} – {}", name, s(st, "tagline")) } else { format!("{}{}", s(page, "title"), s(st, "seo_title_suffix")) };
    let desc = if s(page, "description").is_empty() { s(st, "tagline") } else { s(page, "description") };
    let canonical = if cx.base.is_empty() { String::new() } else { format!("{}{}", cx.base, if is_home { "/".to_string() } else { format!("/{slug}") }) };
    let og = s(st, "seo_og_image");
    let index = s(page, "status") == "published" && st.get("seo_robots_index").and_then(Value::as_bool).unwrap_or(true) && !cx.preview;
    let favicon = if s(st, "seo_favicon").is_empty() {
        format!("data:image/svg+xml,{}", url_enc(&format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'><text y='.9em' font-size='90'>{}</text></svg>", s(st, "logo"))))
    } else {
        s(st, "seo_favicon").to_string()
    };

    let mut h = String::with_capacity(16 * 1024);
    h.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    h.push_str(&format!("<title>{}</title><meta name=\"description\" content=\"{}\">", esc(&title), esc(&text(desc, 200))));
    h.push_str(&format!("<meta name=\"theme-color\" content=\"{}\">", esc(s(st, "primary"))));
    h.push_str(if index { "<meta name=\"robots\" content=\"index,follow\">" } else { "<meta name=\"robots\" content=\"noindex,nofollow\">" });
    if !canonical.is_empty() {
        h.push_str(&format!("<link rel=\"canonical\" href=\"{}\">", esc(&canonical)));
    }
    h.push_str(&format!("<link rel=\"icon\" href=\"{}\">", esc(&favicon)));
    h.push_str(&format!("<meta property=\"og:type\" content=\"website\"><meta property=\"og:title\" content=\"{}\"><meta property=\"og:description\" content=\"{}\"><meta property=\"og:site_name\" content=\"{}\">", esc(&title), esc(&text(desc, 200)), esc(name)));
    if !og.is_empty() {
        h.push_str(&format!("<meta property=\"og:image\" content=\"{}\"><meta name=\"twitter:card\" content=\"summary_large_image\">", esc(og)));
    } else {
        h.push_str("<meta name=\"twitter:card\" content=\"summary\">");
    }
    if !canonical.is_empty() {
        h.push_str(&format!("<meta property=\"og:url\" content=\"{}\">", esc(&canonical)));
    }
    if is_home && index {
        let ld = json!({"@context":"https://schema.org","@type":"SoftwareApplication","name":name,"applicationCategory":"LifestyleApplication","operatingSystem":"Android, Windows, macOS, Linux, Web","description":desc,"offers":{"@type":"Offer","price":"0","priceCurrency":"INR"}});
        h.push_str(&format!("<script type=\"application/ld+json\">{}</script>", ld.to_string().replace('<', "\\u003c")));
    }
    h.push_str(&format!("<style>:root{{--primary:{};--accent:{};--font:{}}}{}</style></head><body>", esc(s(st, "primary")), esc(s(st, "accent")), font_stack(st), CSS));

    if st.get("announcement_on").and_then(Value::as_bool).unwrap_or(false) && !s(st, "announcement_text").is_empty() {
        let u = clean_url(s(st, "announcement_url"));
        h.push_str(&format!("<div class=\"announce\">{}{}</div>", esc(s(st, "announcement_text")), if u.is_empty() { String::new() } else { format!(" <a href=\"{}\">Learn more →</a>", esc(&u)) }));
    }
    if cx.preview {
        h.push_str("<div class=\"announce\" style=\"background:#222;color:#fff\">Preview – this is how the page will look. It is not public until you publish it.</div>");
    }
    // header
    let cta_url = if s(st, "header_cta_url").is_empty() { s(st, "app_url") } else { s(st, "header_cta_url") };
    h.push_str("<header class=\"top\"><div class=\"wrap\"><a class=\"brand\" href=\"/\">");
    h.push_str(&format!("<span class=\"lg\">{}</span><span>{}</span></a>", esc(s(st, "logo")), esc(name)));
    h.push_str("<input type=\"checkbox\" id=\"mt\"><label class=\"burger\" for=\"mt\" aria-label=\"Menu\">☰</label><nav class=\"main\">");
    for (sl, t) in &cx.nav {
        let href = if sl == "home" { "/".to_string() } else { format!("/{sl}") };
        h.push_str(&format!("<a href=\"{}\"{}>{}</a>", esc(&href), if sl == slug { " class=\"on\"" } else { "" }, esc(t)));
    }
    for l in items(st, "nav_links") {
        let u = clean_url(s(l, "url"));
        if !u.is_empty() {
            h.push_str(&format!("<a href=\"{}\">{}</a>", esc(&u), esc(s(l, "label"))));
        }
    }
    h.push_str("</nav>");
    h.push_str(&button(s(st, "header_cta_label"), cta_url, ""));
    h.push_str("</div></header><main>");

    let mods = page.get("modules").and_then(Value::as_array).cloned().unwrap_or_default();
    let mut shown = 0;
    for m in mods.iter().filter(|m| !m.get("hidden").and_then(Value::as_bool).unwrap_or(false)) {
        let out = render_module(m, st, shown);
        if !out.is_empty() {
            // the number only matters for alternating backgrounds; hero/stats/cta do not take part
            if !matches!(s(m, "type"), "hero" | "stats" | "cta") {
                shown += 1;
            }
            h.push_str(&out);
        }
    }
    if shown == 0 && mods.is_empty() {
        h.push_str("<section class=\"sec\"><div class=\"wrap narrow center\"><h2>");
        h.push_str(&esc(s(page, "title")));
        h.push_str("</h2><p class=\"lead\">This page has no content yet.</p></div></section>");
    }
    h.push_str("</main><footer class=\"bot\"><div class=\"wrap\"><div class=\"links\">");
    for (sl, t) in &cx.nav {
        h.push_str(&format!("<a href=\"{}\">{}</a>", if sl == "home" { "/".into() } else { format!("/{}", esc(sl)) }, esc(t)));
    }
    for l in items(st, "socials") {
        let u = clean_url(s(l, "url"));
        if !u.is_empty() {
            h.push_str(&format!("<a href=\"{}\" rel=\"noopener\">{}</a>", esc(&u), esc(s(l, "label"))));
        }
    }
    let gh = clean_url(s(st, "github_url"));
    if !gh.is_empty() {
        h.push_str(&format!("<a href=\"{}\" rel=\"noopener\">Source code</a>", esc(&gh)));
    }
    h.push_str(&format!("</div><div>{} {}</div></div></footer></body></html>", esc(s(st, "logo")), esc(s(st, "footer_text"))));
    h
}

fn url_enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { o.push(b as char) } else { o.push_str(&format!("%{b:02X}")) }
    }
    o
}

pub fn render_404(cx: &Ctx) -> String {
    let page = json!({"slug":"404","title":"Page not found","status":"draft","modules":[{"type":"text","title":"Page not found","body":"The page you are looking for does not exist.\n\n[Go to the home page](/)"}]});
    render_page(&page, cx)
}

pub fn sitemap(pages: &[Value], base: &str) -> String {
    let mut o = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n");
    for p in pages.iter().filter(|p| s(p, "status") == "published") {
        let slug = s(p, "slug");
        let loc = if slug == "home" { format!("{base}/") } else { format!("{base}/{slug}") };
        let d = p.get("updated").and_then(Value::as_i64).unwrap_or(0);
        o.push_str(&format!("<url><loc>{}</loc><lastmod>{}</lastmod></url>\n", esc(&loc), ymd(d)));
    }
    o.push_str("</urlset>\n");
    o
}

/// UTC date as YYYY-MM-DD.
pub fn ymd(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", if m <= 2 { y + 1 } else { y }, m, d)
}

// ───────────────────────── default content ─────────────────────────

fn m(v: Value) -> Value {
    clean_modules(&Value::Array(vec![v])).as_array().and_then(|a| a.first().cloned()).unwrap_or(Value::Null)
}

/// Pages created the first time the server starts: (slug, title, description, in_nav, nav_order, modules).
pub fn default_pages() -> Vec<(&'static str, &'static str, &'static str, bool, i64, Value)> {
    let home = Value::Array(vec![
        m(json!({"type":"hero","eyebrow":"Free · Private · No sign-up","title":"A beautiful marriage biodata, ready in minutes","subtitle":"Create a traditional, print-ready biodata in English or any of 22 Indian languages. 32 templates with Lord Ganesha designs, photo, horoscope and family details – saved only on your own device.","primary_label":"Create my biodata","primary_url":"https://singhmahadev2024-spec.github.io/vivah-biodata/","secondary_label":"Download the app","secondary_url":"/download","note":"Works on Android, Windows, macOS, Linux and in your browser."})),
        m(json!({"type":"stats","items":[{"value":"32","label":"Ready templates"},{"value":"23","label":"Languages"},{"value":"200+","label":"Ganesha designs"},{"value":"₹0","label":"Cost, forever"}]})),
        m(json!({"type":"features","title":"Everything a good biodata needs","subtitle":"Built for Indian families – simple for you, polished for the reader.","items":[
            {"icon":"🪔","title":"Ganesha & traditional designs","text":"Choose a top emblem and a faint Ganesha behind the text, in 200+ decorated designs and 20 colours."},
            {"icon":"🌐","title":"23 languages","text":"Hindi, Marathi, Tamil, Telugu, Bengali, Gujarati, Punjabi, Urdu and more – with the right fonts."},
            {"icon":"📄","title":"PDF, print, image","text":"A4 or US Letter PDF, a PNG for WhatsApp status, or a web page you can print anywhere."},
            {"icon":"👨‍👩‍👧‍👦","title":"Complete family details","text":"Brothers and sisters with spouses and occupations, up to 6 children, education, horoscope and contact."},
            {"icon":"🔒","title":"Private by design","text":"Your biodata stays on your device. Nothing is uploaded unless you choose to share it."},
            {"icon":"✏️","title":"Your own fields","text":"Add up to 6 extra fields in every section and rename them as you like."}]})),
        m(json!({"type":"steps","title":"Three simple steps","items":[
            {"title":"Fill in your details","text":"Pick the language, then enter personal, family, education, horoscope and contact details with easy drop-downs for dates, height and weight."},
            {"title":"Choose a template","text":"Preview live. Change the theme colour, the Ganesha design, the paper size and the font."},
            {"title":"Save and share","text":"Download a PDF, print it, or send it straight to WhatsApp or email."}]})),
        m(json!({"type":"pricing","title":"Free. Really.","subtitle":"No watermark, no account, no limit.","items":[
            {"name":"Everyone","price":"₹0","period":"forever","features":"All 32 templates\nAll 23 languages\nPDF, print, PNG, web page\nAndroid, Windows, macOS, Linux and web\nOpen source","cta_label":"Start now","cta_url":"https://singhmahadev2024-spec.github.io/vivah-biodata/","highlight":true}]})),
        m(json!({"type":"faq","title":"Questions people ask","items":[
            {"q":"Is my biodata stored online?","a":"No. Everything stays on your device. The app can optionally send anonymous usage counts, but only if you agree, and never the contents of your biodata."},
            {"q":"Is it really free?","a":"Yes. There is no watermark and no sign-up. The project is open source."},
            {"q":"Which devices does it work on?","a":"Android phones and tablets, Windows, macOS, Linux and any modern web browser. The Android app is a single APK that works on all phones."},
            {"q":"How do I update the app?","a":"Open Menu → Updates inside the app. On Android it can download updates in the background."},
            {"q":"Can I print it on A4?","a":"Yes – choose A4 or US Letter and save as PDF or print directly."}]})),
        m(json!({"type":"cta","title":"Make your biodata today","subtitle":"It takes about five minutes.","label":"Open the app","url":"https://singhmahadev2024-spec.github.io/vivah-biodata/"})),
    ]);
    let download = Value::Array(vec![
        m(json!({"type":"download","title":"Download Vivah Biodata Maker","subtitle":"One app for every device. Free, with no account."})),
        m(json!({"type":"steps","title":"Installing on Android","items":[
            {"title":"Download the APK","text":"Tap the Android button above on your phone."},
            {"title":"Allow the install","text":"If Android asks, allow “Install unknown apps” for your browser, then open the file."},
            {"title":"Update later from the app","text":"Menu → Updates checks for new versions and can download them in the background."}]})),
    ]);
    let privacy = Value::Array(vec![m(json!({"type":"text","title":"Privacy","body":"**Your biodata stays on your device.** The app does not upload the details you type.\n\n## Optional usage statistics\nIf you tick the box in the app, it sends anonymous events such as “template chosen” or “PDF saved”, plus the platform, app version and language. It never sends names, photos, phone numbers or any text from your biodata. These records are deleted automatically after a few days.\n\n## This website\nThis website does not use advertising cookies. The admin area uses a sign-in cookie for the site owner only.\n\n## Contact\nQuestions about privacy? Use the contact details on the Contact page.\n\n_Edit this page in the admin panel so it matches how you run the service._"}))]);
    let contact = Value::Array(vec![m(json!({"type":"contact","title":"Contact us","subtitle":"Questions, feedback or ideas? We would love to hear from you."}))]);
    vec![
        ("home", "Home", "Create a beautiful, traditional marriage biodata for free in English or any Indian language. Works on Android, Windows, macOS, Linux and the web.", true, 10, home),
        ("download", "Download", "Download Vivah Biodata Maker for Android, Windows, macOS and Linux, or use it in your browser.", true, 20, download),
        ("contact", "Contact", "Get in touch with the Vivah Biodata Maker team.", true, 30, contact),
        ("privacy", "Privacy", "How Vivah Biodata Maker handles your data.", false, 90, privacy),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cx(st: &Value) -> Ctx<'_> {
        Ctx { settings: st, nav: vec![("home".into(), "Home".into())], base: "https://example.org".into(), preview: false }
    }

    #[test]
    fn user_text_is_escaped_and_urls_are_restricted() {
        let st = default_settings();
        let mods = clean_modules(&json!([{"type":"text","title":"<script>alert(1)</script>","body":"hi [x](javascript:alert(1)) <img src=x onerror=1> **b**"},
            {"type":"hero","title":"T","primary_label":"Go","primary_url":"javascript:alert(1)","secondary_label":"Ok","secondary_url":"https://a.b/c"},{"type":"evil","x":1}]));
        assert_eq!(mods.as_array().unwrap().len(), 2, "unknown module types are dropped");
        let page = json!({"slug":"x","title":"X","status":"published","modules":mods});
        let h = render_page(&page, &cx(&st));
        // the text may still *show* "javascript:" (escaped, harmless) but it must never become a link or tag
        assert!(!h.contains("<script>alert") && !h.contains("href=\"javascript") && !h.contains("<img src=x"));
        assert!(h.contains("&lt;script&gt;") && h.contains("<strong>b</strong>") && h.contains("https://a.b/c"));
    }

    #[test]
    fn default_pages_render_and_sitemap_lists_published() {
        let st = default_settings();
        let mut pages = vec![];
        for (i, (slug, title, desc, nav, ord, mods)) in default_pages().into_iter().enumerate() {
            let p = json!({"id":i,"slug":slug,"title":title,"description":desc,"status":"published","in_nav":nav,"nav_order":ord,"modules":mods,"updated":1_800_000_000});
            let h = render_page(&p, &cx(&st));
            assert!(h.contains("<title>") && h.len() > 3000, "{slug} renders");
            pages.push(p);
        }
        let home = render_page(&pages[0], &cx(&st));
        assert!(home.contains("Everything a good biodata needs") && home.contains("application/ld+json") && home.contains("index,follow"));
        let sm = sitemap(&pages, "https://example.org");
        assert!(sm.contains("<loc>https://example.org/</loc>") && sm.contains("/download") && sm.contains("2027-01-15"));
    }

    #[test]
    fn drafts_and_previews_are_noindex() {
        let st = default_settings();
        let p = json!({"slug":"x","title":"X","status":"draft","modules":[]});
        assert!(render_page(&p, &cx(&st)).contains("noindex"));
    }

    #[test]
    fn settings_are_cleaned() {
        let s = clean_settings(&json!({"primary":"red","accent":"#00ff00","site_url":"javascript:1","app_url":"https://a.b","bogus":1,"nav_links":[{"label":"A","url":"/x"},{"label":"B","url":"bad"}]}));
        assert_eq!(s["primary"], "#7a1f2e");
        assert_eq!(s["accent"], "#00ff00");
        assert_eq!(s["site_url"], "");
        assert!(s.get("bogus").is_none());
        assert_eq!(s["nav_links"].as_array().unwrap().len(), 1);
        assert_eq!(clean_slug(" About Us!! "), "about-us");
    }

    #[test]
    fn schema_covers_every_module() {
        let sch = schema_json();
        assert_eq!(sch.as_array().unwrap().len(), MODULES.len());
        assert!(sch[0]["fields"].as_array().unwrap().iter().any(|f| f["k"] == "title"));
    }
}
