//! Vivah Biodata Maker – one Rust codebase for web, desktop and Android.
//!
//! All data handling lives in `biodata-core`; this crate is only the editor UI.
//! Platform-specific bits (file picking, downloads, printing, local storage)
//! use the webview's own browser APIs through `document::eval`, which behaves
//! the same on the web, desktop and mobile Dioxus renderers.

use biodata_core::suggestions as sg;
use biodata_core::{
    render_html, sample, validate, Biodata, Date, Gender, Invocation, Language, Severity,
    TemplateKind,
};
use dioxus::prelude::*;

const CSS: &str = include_str!("style.css");

const LOAD_JS: &str = r#"
var d = new Date();
dioxus.send(d.getFullYear() + "-" + (d.getMonth() + 1) + "-" + d.getDate());
var v = "";
try { v = localStorage.getItem("vivah_biodata_v1") || ""; } catch (e) {}
dioxus.send(v);
"#;

const SAVE_JS: &str = r#"
var v = await dioxus.recv();
try { localStorage.setItem("vivah_biodata_v1", v); } catch (e) {}
"#;

// Lets the user pick an image, downscales it to max 700px and returns a JPEG data URL.
const PHOTO_JS: &str = r#"
var input = document.createElement("input");
input.type = "file";
input.accept = "image/*";
input.oncancel = function () { dioxus.send(""); };
input.onchange = function () {
  var f = input.files && input.files[0];
  if (!f) { dioxus.send(""); return; }
  var url = URL.createObjectURL(f);
  var img = new Image();
  img.onload = function () {
    var max = 700, w = img.width, h = img.height;
    var s = Math.min(1, max / Math.max(w, h));
    w = Math.round(w * s); h = Math.round(h * s);
    var c = document.createElement("canvas");
    c.width = w; c.height = h;
    c.getContext("2d").drawImage(img, 0, 0, w, h);
    URL.revokeObjectURL(url);
    dioxus.send(c.toDataURL("image/jpeg", 0.85));
  };
  img.onerror = function () { dioxus.send(""); };
  img.src = url;
};
input.click();
"#;

const IMPORT_JS: &str = r#"
var input = document.createElement("input");
input.type = "file";
input.accept = ".json,application/json";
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
"#;

const DOWNLOAD_JS: &str = r#"
var name = await dioxus.recv();
var mime = await dioxus.recv();
var text = await dioxus.recv();
var blob = new Blob([text], { type: mime });
var a = document.createElement("a");
a.href = URL.createObjectURL(blob);
a.download = name;
document.body.appendChild(a);
a.click();
a.remove();
"#;

const PRINT_JS: &str = r#"
var f = document.getElementById("preview");
if (f && f.contentWindow) { f.contentWindow.focus(); f.contentWindow.print(); } else { window.print(); }
"#;

// Fits the 794px-wide A4 preview into its pane and grows the frame to the content height.
const FIT_JS: &str = r#"
window.__fitPreview = function () {
  var f = document.getElementById("preview");
  var box = document.getElementById("sheetbox");
  var pane = document.getElementById("pane-preview");
  if (!f || !box || !pane) return;
  try {
    var d = f.contentDocument;
    if (d && d.documentElement) {
      f.style.height = Math.max(1123, d.documentElement.scrollHeight) + "px";
    }
  } catch (e) {}
  var avail = pane.clientWidth - 28;
  if (avail <= 0) return;
  var s = Math.min(1, avail / 794);
  f.style.transformOrigin = "top left";
  f.style.transform = "scale(" + s + ")";
  box.style.width = (794 * s) + "px";
  box.style.height = (f.offsetHeight * s) + "px";
};
if (!window.__fitBound) { window.__fitBound = true; window.addEventListener("resize", function () { window.__fitPreview(); }); }
setTimeout(window.__fitPreview, 60);
setTimeout(window.__fitPreview, 300);
"#;

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(desktop! {
            dioxus::desktop::Config::new()
                .with_menu(None)
                .with_window(
                    dioxus::desktop::WindowBuilder::new()
                        .with_title("Vivah – Matrimonial Biodata Maker")
                        .with_inner_size(dioxus::desktop::LogicalSize::new(1280.0, 860.0))
                        .with_min_inner_size(dioxus::desktop::LogicalSize::new(480.0, 600.0)),
                )
        })
        .launch(App);
}

fn file_stem(b: &Biodata) -> String {
    let slug: String = b
        .personal
        .full_name
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let slug = slug
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if slug.is_empty() {
        "biodata".to_string()
    } else {
        format!("biodata-{slug}")
    }
}

fn download(name: String, mime: &str, text: String) {
    let ev = document::eval(DOWNLOAD_JS);
    let _ = ev.send(name);
    let _ = ev.send(mime.to_string());
    let _ = ev.send(text);
}

#[component]
fn TextField(
    label: &'static str,
    value: String,
    oninput: EventHandler<String>,
    #[props(default)] list: &'static [&'static str],
    #[props(default)] multiline: bool,
    #[props(default)] full: bool,
    #[props(default)] placeholder: &'static str,
) -> Element {
    let dl = format!(
        "dl-{}",
        label.replace(|c: char| !c.is_ascii_alphanumeric(), "-")
    );
    rsx! {
        label { class: if full { "f full" } else { "f" },
            span { "{label}" }
            if multiline {
                textarea {
                    rows: "4",
                    value: "{value}",
                    placeholder: "{placeholder}",
                    oninput: move |e| oninput.call(e.value()),
                }
            } else {
                input {
                    r#type: "text",
                    value: "{value}",
                    placeholder: "{placeholder}",
                    list: if list.is_empty() { String::new() } else { dl.clone() },
                    oninput: move |e| oninput.call(e.value()),
                }
            }
            if !list.is_empty() {
                datalist { id: "{dl}",
                    for o in list.iter() {
                        option { value: "{o}" }
                    }
                }
            }
        }
    }
}

#[component]
fn Select(
    label: &'static str,
    value: usize,
    options: Vec<&'static str>,
    onchange: EventHandler<usize>,
) -> Element {
    rsx! {
        label { class: "f",
            span { "{label}" }
            select {
                value: "{value}",
                onchange: move |e| {
                    if let Ok(i) = e.value().parse::<usize>() {
                        onchange.call(i);
                    }
                },
                for (i, o) in options.iter().enumerate() {
                    option { value: "{i}", selected: i == value, "{o}" }
                }
            }
        }
    }
}

#[component]
fn Card(title: &'static str, #[props(default)] open: bool, children: Element) -> Element {
    rsx! {
        details { class: "card", open,
            summary { "{title}" }
            div { class: "body", {children} }
        }
    }
}

// Plain text field bound to a field path on the `Biodata` signal.
macro_rules! f {
    ($bio:ident, $label:expr, $($path:tt)+) => {
        rsx! { TextField {
            label: $label,
            value: $bio.read().$($path)+.clone(),
            oninput: move |v: String| { $bio.write().$($path)+ = v; },
        } }
    };
}
// Same, with an autocomplete list.
macro_rules! fl {
    ($bio:ident, $label:expr, $list:expr, $($path:tt)+) => {
        rsx! { TextField {
            label: $label,
            list: $list,
            value: $bio.read().$($path)+.clone(),
            oninput: move |v: String| { $bio.write().$($path)+ = v; },
        } }
    };
}
// Full-width multi-line field.
macro_rules! fm {
    ($bio:ident, $label:expr, $($path:tt)+) => {
        rsx! { TextField {
            label: $label,
            multiline: true,
            full: true,
            value: $bio.read().$($path)+.clone(),
            oninput: move |v: String| { $bio.write().$($path)+ = v; },
        } }
    };
}

#[component]
fn App() -> Element {
    let mut bio = use_signal(Biodata::default);
    let mut today = use_signal(|| None::<Date>);
    let mut loaded = use_signal(|| false);
    let mut tab = use_signal(|| 0u8);
    let mut status = use_signal(String::new);
    let mut confirm_clear = use_signal(|| false);

    // Restore today's date and the autosaved draft once at startup.
    use_future(move || async move {
        let mut ev = document::eval(LOAD_JS);
        if let Ok(s) = ev.recv::<String>().await {
            today.set(Date::parse(&s));
        }
        if let Ok(s) = ev.recv::<String>().await {
            if !s.is_empty() {
                if let Ok(b) = Biodata::from_json(&s) {
                    bio.set(b);
                }
            }
        }
        loaded.set(true);
    });

    // Autosave on every change (only after the draft has been restored).
    use_effect(move || {
        let snapshot = bio.read().to_json();
        if !*loaded.read() {
            return;
        }
        let ev = document::eval(SAVE_JS);
        let _ = ev.send(snapshot);
    });

    let html = use_memo(move || render_html(&bio.read(), today.read().as_ref()));

    // Re-fit the preview whenever it changes or the tab is switched.
    use_effect(move || {
        let _ = html();
        let _ = tab();
        document::eval(FIT_JS);
    });

    let issues = use_memo(move || match *today.read() {
        Some(t) => validate(&bio.read(), &t),
        None => Vec::new(),
    });

    let pick_photo = move |_| {
        spawn(async move {
            let mut ev = document::eval(PHOTO_JS);
            if let Ok(s) = ev.recv::<String>().await {
                if s.starts_with("data:image/") {
                    bio.write().personal.photo = Some(s);
                }
            }
        });
    };

    let import_json = move |_| {
        spawn(async move {
            let mut ev = document::eval(IMPORT_JS);
            if let Ok(s) = ev.recv::<String>().await {
                if !s.is_empty() {
                    match Biodata::from_json(&s) {
                        Ok(b) => {
                            bio.set(b);
                            status.set("Biodata imported.".into());
                        }
                        Err(e) => status.set(format!("Import failed: {e}")),
                    }
                }
            }
        });
    };

    let lang_idx = Language::ALL
        .iter()
        .position(|x| *x == bio.read().settings.language)
        .unwrap_or(0);
    let tpl_idx = TemplateKind::ALL
        .iter()
        .position(|x| *x == bio.read().settings.template)
        .unwrap_or(0);
    let inv_idx = Invocation::ALL
        .iter()
        .position(|x| *x == bio.read().settings.invocation)
        .unwrap_or(0);
    let gen_idx = Gender::ALL
        .iter()
        .position(|x| *x == bio.read().personal.gender)
        .unwrap_or(0);
    let has_photo = bio.read().personal.photo.is_some();
    let photo_src = bio.read().personal.photo.clone().unwrap_or_default();
    let extras = bio.read().extra.clone();
    let issue_list = issues.read().clone();

    rsx! {
        style { "{CSS}" }
        div { class: "app",
            div { class: "topbar",
                span { class: "brand", "🪔 Vivah Biodata Maker" }
                if !status.read().is_empty() {
                    span { class: "hint", style: "color:#fff1cf", "{status}" }
                }
                button {
                    class: "btn",
                    title: "Fill the form with an example",
                    onclick: move |_| {
                        bio.set(sample());
                        status.set("Sample loaded.".into());
                    },
                    "Sample"
                }
                button {
                    class: if confirm_clear() { "btn danger" } else { "btn" },
                    onclick: move |_| {
                        if confirm_clear() {
                            bio.set(Biodata::default());
                            confirm_clear.set(false);
                            status.set("Cleared.".into());
                        } else {
                            confirm_clear.set(true);
                        }
                    },
                    if confirm_clear() { "Tap again to clear all" } else { "Clear" }
                }
                button { class: "btn", title: "Load a saved .json file", onclick: import_json, "Open…" }
                button {
                    class: "btn",
                    title: "Save your data as a .json file",
                    onclick: move |_| {
                        let b = bio.read().clone();
                        download(format!("{}.json", file_stem(&b)), "application/json", b.to_json());
                    },
                    "Save .json"
                }
                button {
                    class: "btn",
                    title: "Download a standalone HTML file",
                    onclick: move |_| {
                        let b = bio.read().clone();
                        let t = *today.read();
                        download(format!("{}.html", file_stem(&b)), "text/html", render_html(&b, t.as_ref()));
                    },
                    "Download HTML"
                }
                button {
                    class: "btn primary",
                    title: "Print or choose 'Save as PDF' in the print dialog",
                    onclick: move |_| {
                        document::eval(PRINT_JS);
                    },
                    "Print / PDF"
                }
            }

            div { class: "tabs",
                button { class: if tab() == 0 { "on" } else { "" }, onclick: move |_| tab.set(0), "Edit" }
                button { class: if tab() == 1 { "on" } else { "" }, onclick: move |_| tab.set(1), "Preview" }
            }

            div { class: "main",
                div { id: "pane-edit", class: if tab() == 0 { "pane" } else { "pane off" },

                    Card { title: "Design", open: true,
                        Select {
                            label: "Biodata language",
                            value: lang_idx,
                            options: Language::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                            onchange: move |i: usize| bio.write().settings.language = Language::ALL[i],
                        }
                        Select {
                            label: "Template",
                            value: tpl_idx,
                            options: TemplateKind::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                            onchange: move |i: usize| bio.write().settings.template = TemplateKind::ALL[i],
                        }
                        Select {
                            label: "Invocation (top of page)",
                            value: inv_idx,
                            options: Invocation::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                            onchange: move |i: usize| bio.write().settings.invocation = Invocation::ALL[i],
                        }
                        if bio.read().settings.invocation == Invocation::Custom {
                            {f!(bio, "Custom invocation text", settings.custom_invocation)}
                        }
                    }

                    if !issue_list.is_empty() {
                        details { class: "card", open: true,
                            summary { "Checks ({issue_list.len()})" }
                            ul { class: "issues",
                                for (i, it) in issue_list.iter().enumerate() {
                                    li { key: "{i}", class: if it.severity == Severity::Error { "error" } else { "" }, "{it.message}" }
                                }
                            }
                        }
                    }

                    Card { title: "Personal details", open: true,
                        div { class: "photo-row full",
                            if has_photo {
                                img { class: "photo-thumb", src: "{photo_src}", alt: "Photograph" }
                            } else {
                                div { class: "photo-empty", "No photo" }
                            }
                            div {
                                button { class: "btn dark", onclick: pick_photo, if has_photo { "Change photo" } else { "Add photo" } }
                                if has_photo {
                                    button {
                                        class: "btn dark",
                                        style: "margin-left:6px",
                                        onclick: move |_| bio.write().personal.photo = None,
                                        "Remove"
                                    }
                                }
                                p { class: "hint", "Photos stay on your device and are resized automatically." }
                            }
                        }
                        div { class: "full", {f!(bio, "Full name", personal.full_name)} }
                        Select {
                            label: "Gender",
                            value: gen_idx,
                            options: Gender::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                            onchange: move |i: usize| bio.write().personal.gender = Gender::ALL[i],
                        }
                        TextField {
                            label: "Date of birth (DD/MM/YYYY)",
                            placeholder: "14/08/1998",
                            value: bio.read().personal.dob.clone(),
                            oninput: move |v: String| bio.write().personal.dob = v,
                        }
                        {f!(bio, "Time of birth", personal.time_of_birth)}
                        {f!(bio, "Place of birth", personal.place_of_birth)}
                        {f!(bio, "Height", personal.height)}
                        {f!(bio, "Weight", personal.weight)}
                        {fl!(bio, "Complexion", sg::COMPLEXION, personal.complexion)}
                        {fl!(bio, "Body type", sg::BODY_TYPE, personal.body_type)}
                        {fl!(bio, "Blood group", sg::BLOOD_GROUP, personal.blood_group)}
                        {fl!(bio, "Marital status", sg::MARITAL_STATUS, personal.marital_status)}
                        {fl!(bio, "Religion", sg::RELIGION, personal.religion)}
                        {f!(bio, "Caste", personal.caste)}
                        {f!(bio, "Sub-caste", personal.sub_caste)}
                        {f!(bio, "Gotra", personal.gotra)}
                        {fl!(bio, "Mother tongue", sg::MOTHER_TONGUE, personal.mother_tongue)}
                        {fl!(bio, "Diet", sg::DIET, personal.diet)}
                        {fl!(bio, "Physical status", sg::PHYSICAL_STATUS, personal.physical_status)}
                    }

                    Card { title: "About me",
                        {fm!(bio, "A few lines about yourself", about.about_me)}
                    }

                    Card { title: "Horoscope",
                        {fl!(bio, "Rashi", sg::RASHI, horoscope.rashi)}
                        {fl!(bio, "Nakshatra", sg::NAKSHATRA, horoscope.nakshatra)}
                        {fl!(bio, "Charan", sg::CHARAN, horoscope.charan)}
                        {fl!(bio, "Manglik", sg::MANGLIK, horoscope.manglik)}
                        {fl!(bio, "Gan", sg::GAN, horoscope.gan)}
                        {fl!(bio, "Nadi", sg::NADI, horoscope.nadi)}
                    }

                    Card { title: "Education & profession",
                        {f!(bio, "Highest qualification", education.qualification)}
                        {f!(bio, "Education details", education.details)}
                        {f!(bio, "Occupation", education.occupation)}
                        {f!(bio, "Company / organisation", education.company)}
                        {f!(bio, "Designation", education.designation)}
                        {f!(bio, "Annual income", education.income)}
                        {f!(bio, "Work location", education.work_location)}
                    }

                    Card { title: "Family",
                        {f!(bio, "Father's name", family.father_name)}
                        {f!(bio, "Father's occupation", family.father_occupation)}
                        {f!(bio, "Mother's name", family.mother_name)}
                        {f!(bio, "Mother's occupation", family.mother_occupation)}
                        {f!(bio, "Brother(s)", family.brothers)}
                        {f!(bio, "Sister(s)", family.sisters)}
                        {fl!(bio, "Family type", sg::FAMILY_TYPE, family.family_type)}
                        {fl!(bio, "Family values", sg::FAMILY_VALUES, family.family_values)}
                        {fl!(bio, "Family status", sg::FAMILY_STATUS, family.family_status)}
                        {f!(bio, "Native place", family.native_place)}
                        div { class: "full", {f!(bio, "Maternal uncle (Mama) & place", family.maternal_uncle)} }
                        {fm!(bio, "About family", family.about_family)}
                    }

                    Card { title: "Partner expectations",
                        {fm!(bio, "What you are looking for", about.expectations)}
                    }

                    Card { title: "Contact",
                        {f!(bio, "Contact person", contact.contact_person)}
                        {f!(bio, "Mobile", contact.mobile)}
                        {f!(bio, "Alternate mobile", contact.alt_mobile)}
                        {f!(bio, "Email", contact.email)}
                        {fm!(bio, "Address", contact.address)}
                    }

                    Card { title: "Additional details",
                        for (i, x) in extras.iter().enumerate() {
                            div { key: "{i}", class: "row full",
                                TextField {
                                    label: "Label",
                                    value: x.label.clone(),
                                    oninput: move |v: String| {
                                        if let Some(e) = bio.write().extra.get_mut(i) {
                                            e.label = v;
                                        }
                                    },
                                }
                                TextField {
                                    label: "Value",
                                    value: x.value.clone(),
                                    oninput: move |v: String| {
                                        if let Some(e) = bio.write().extra.get_mut(i) {
                                            e.value = v;
                                        }
                                    },
                                }
                                button {
                                    class: "btn dark",
                                    title: "Remove this row",
                                    onclick: move |_| {
                                        bio.write().extra.remove(i);
                                    },
                                    "✕"
                                }
                            }
                        }
                        div { class: "full",
                            button {
                                class: "btn dark",
                                onclick: move |_| bio.write().extra.push(Default::default()),
                                "+ Add a row (hobbies, manglik note, …)"
                            }
                        }
                    }
                }

                div { id: "pane-preview", class: if tab() == 1 { "pane" } else { "pane off" },
                    div { id: "sheetbox",
                        iframe { id: "preview", title: "Biodata preview", srcdoc: html() }
                    }
                }
            }
        }
    }
}
