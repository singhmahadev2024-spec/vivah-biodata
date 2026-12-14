//! "Save & share" and "My biodatas" dialogs.

use super::widgets::Modal;
use crate::platform;
use crate::state::{AppState, Dialog, LibraryEntry};
use biodata_core::design::art_preview_uri;
use biodata_core::{render_html, render_text, Art, Biodata};
use dioxus::prelude::*;

#[component]
fn Choice(icon: &'static str, kind: &'static str, title: &'static str, desc: &'static str, onclick: EventHandler<()>) -> Element {
    let st = use_context::<AppState>();
    rsx! {
        button { class: "opt", onclick: move |_| {
                st.track("export", serde_json::json!({ "kind": kind }));
                onclick.call(())
            },
            span { class: "ico", "{icon}" }
            span { class: "ot", "{title}" }
            span { class: "od", "{desc}" }
        }
    }
}

#[component]
pub fn SaveDialog() -> Element {
    let mut st = use_context::<AppState>();
    let t = crate::ui_text::ui(st.language());
    let text = move || render_text(&st.bio.read(), st.today.read().as_ref());
    let title = move || {
        let n = st.bio.read().personal.full_name.trim().to_string();
        if n.is_empty() { "Biodata".to_string() } else { format!("Biodata – {n}") }
    };

    rsx! {
        Modal { title: t.save_share, wide: true,
            div { class: "optgrid",
                Choice {
                    icon: "📕", kind: "pdf", title: "PDF file",
                    desc: "Saves a ready PDF straight to your device – no print dialog needed.",
                    onclick: move |_| {
                        let name = format!("{}.pdf", st.file_stem());
                        let paper = st.bio.read().settings.paper.css().to_lowercase();
                        st.say("Preparing the PDF…");
                        spawn(async move {
                            match platform::export_pdf(&paper).await {
                                Some(url) => {
                                    let m = platform::download_data_url(&name, "application/pdf", url).await;
                                    st.dialog.set(Dialog::None);
                                    st.say(m);
                                }
                                None => {
                                    st.track("export_failed", serde_json::json!({ "kind": "pdf" }));
                                    st.say("Couldn't create the PDF here – try “Print…” and choose Save as PDF.");
                                }
                            }
                        });
                    },
                }
                Choice {
                    icon: "🖨️", kind: "print", title: t.print_pdf,
                    desc: "Opens the print dialog (text stays selectable).",
                    onclick: move |_| {
                        st.dialog.set(Dialog::None);
                        spawn(async move {
                            let html = render_html(&st.bio.read(), st.today.read().as_ref());
                            let paper = st.bio.read().settings.paper.css();
                            if !platform::print(html, paper, title()).await {
                                st.say("Printing isn't available here – use “Web page (.html)” and print it from a browser.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "🌐", kind: "html", title: t.web_page,
                    desc: "One self-contained file; open and print anywhere.",
                    onclick: move |_| {
                        let b = st.bio.read().clone();
                        let today = *st.today.read();
                        let name = format!("{}.html", st.file_stem());
                        spawn(async move {
                            let m = platform::download(&name, "text/html", render_html(&b, today.as_ref())).await;
                            st.say(m);
                        });
                    },
                }
                Choice {
                    icon: "💾", kind: "json", title: t.backup,
                    desc: "Re-open later with “Open…” and keep editing.",
                    onclick: move |_| {
                        let name = format!("{}.json", st.file_stem());
                        let json = st.bio.read().to_json();
                        spawn(async move {
                            let m = platform::download(&name, "application/json", json).await;
                            st.say(m);
                        });
                    },
                }
                Choice {
                    icon: "📄", kind: "txt", title: t.plain_text,
                    desc: "Line by line, ready for SMS or notes.",
                    onclick: move |_| {
                        let name = format!("{}.txt", st.file_stem());
                        let body = text();
                        spawn(async move {
                            let m = platform::download(&name, "text/plain", body).await;
                            st.say(m);
                        });
                    },
                }
                Choice {
                    icon: "📋", kind: "copy", title: t.copy_text,
                    desc: "Copies every section, one field per line.",
                    onclick: move |_| {
                        spawn(async move {
                            let ok = platform::copy_text(text()).await;
                            st.say(if ok { "Copied to clipboard." } else { "Couldn't access the clipboard." });
                        });
                    },
                }
                Choice {
                    icon: "🖼️", kind: "png", title: t.png_image,
                    desc: "One image of the whole biodata, for status or chat.",
                    onclick: move |_| {
                        let name = format!("{}.png", st.file_stem());
                        spawn(async move {
                            match platform::export_png().await {
                                Some(url) => {
                                    let m = platform::download_data_url(&name, "image/png", url).await;
                                    st.say(m);
                                }
                                None => st.say("Couldn't create the picture here – use Print / Save as PDF instead."),
                            }
                        });
                    },
                }
                Choice {
                    icon: "💬", kind: "whatsapp", title: t.whatsapp,
                    desc: "Send the text version to a contact or group.",
                    onclick: move |_| {
                        spawn(async move {
                            let url = format!("https://wa.me/?text={}", platform::url_encode(&text()));
                            if !platform::open_url(url).await {
                                let _ = platform::copy_text(text()).await;
                                st.say("Couldn't open WhatsApp – the text was copied instead.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "📤", kind: "share", title: t.share,
                    desc: "Use this device's share sheet (where supported).",
                    onclick: move |_| {
                        spawn(async move {
                            if !platform::share(title(), text()).await {
                                let _ = platform::copy_text(text()).await;
                                st.say("Sharing isn't available here – the text was copied instead.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "✉️", kind: "email", title: t.email,
                    desc: "Starts an email with the text version.",
                    onclick: move |_| {
                        spawn(async move {
                            let url = format!("mailto:?subject={}&body={}", platform::url_encode(&title()), platform::url_encode(&text()));
                            if !platform::open_url(url).await {
                                st.say("Couldn't open an email app.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "🗂️", kind: "library", title: t.to_library,
                    desc: "Keep several biodatas on this device.",
                    onclick: move |_| st.dialog.set(Dialog::Library),
                }
            }
        }
    }
}

#[component]
pub fn LibraryDialog() -> Element {
    let mut st = use_context::<AppState>();
    let t = crate::ui_text::ui(st.language());
    let mut name = use_signal(|| {
        let n = st.bio.read().personal.full_name.trim().to_string();
        if n.is_empty() { "My biodata".to_string() } else { n }
    });
    let entries = st.library.read().clone();

    rsx! {
        Modal { title: t.library, wide: false,
            div { class: "libsave",
                input {
                    r#type: "text",
                    value: "{name}",
                    placeholder: "Name",
                    oninput: move |e| name.set(e.value()),
                }
                button {
                    class: "btn primary",
                    onclick: move |_| {
                        let n = name.read().trim().to_string();
                        if n.is_empty() {
                            st.say("Give it a name first.");
                            return;
                        }
                        let data = st.bio.read().to_json();
                        let saved = (*st.today.read()).map(|d| d.to_display()).unwrap_or_default();
                        let mut lib = st.library;
                        let mut l = lib.write();
                        if let Some(e) = l.iter_mut().find(|e| e.name == n) {
                            e.data = data;
                            e.saved = saved;
                        } else {
                            let id = l.iter().map(|e| e.id).max().unwrap_or(0) + 1;
                            l.insert(0, LibraryEntry { id, name: n.clone(), saved, data });
                        }
                        drop(l);
                        st.persist_library();
                        st.say(format!("Saved “{n}”."));
                    },
                    "{t.save_current}"
                }
            }
            if entries.is_empty() {
                p { class: "hint", "Nothing saved yet. Saved biodatas stay on this device only." }
            }
            ul { class: "lib",
                for e in entries {
                    li { key: "{e.id}",
                        div { class: "li-main",
                            b { "{e.name}" }
                            span { class: "hint", "{e.saved}" }
                        }
                        button {
                            class: "btn dark",
                            onclick: {
                                let data = e.data.clone();
                                let n = e.name.clone();
                                move |_| match Biodata::from_json(&data) {
                                    Ok(b) => {
                                        st.bio.set(b);
                                        st.dialog.set(Dialog::None);
                                        st.say(format!("Opened “{n}”."));
                                    }
                                    Err(err) => st.say(format!("Couldn't open: {err}")),
                                }
                            },
                            "{t.open_btn}"
                        }
                        button {
                            class: "btn dark",
                            title: "Delete",
                            onclick: {
                                let id = e.id;
                                move |_| {
                                    st.library.write().retain(|x| x.id != id);
                                    st.persist_library();
                                }
                            },
                            "✕"
                        }
                    }
                }
            }
        }
    }
}

/// All 100 generated decorated designs, for the page-top emblem or the faint background.
#[component]
pub fn ArtBrowserDialog(top: bool) -> Element {
    let st = use_context::<AppState>();
    let current = {
        let b = st.bio.read();
        if top { b.settings.emblem_art } else { b.settings.watermark_art }
    };
    let title: &'static str = if top {
        "200 decorated Ganesha designs – page top"
    } else {
        "200 decorated Ganesha designs – background"
    };
    rsx! {
        Modal { title, wide: true,
            p { class: "sub", "100 designs in the page colours" }
            div { class: "artgrid big",
                for a in Art::generated() {
                    ArtTile { key: "g-{a.name()}", art: a, top, current }
                }
            }
            p { class: "sub", "100 designs, each in its own colour (pick a colour swatch afterwards to change it)" }
            div { class: "artgrid big",
                for a in Art::tinted() {
                    ArtTile { key: "t-{a.name()}", art: a, top, current }
                }
            }
        }
    }
}

#[component]
fn ArtTile(art: Art, top: bool, current: Art) -> Element {
    let mut st = use_context::<AppState>();
    rsx! {
        button {
            class: if art == current { "art on" } else { "art" },
            title: "{art.name()}",
            onclick: move |_| {
                st.pick_art(top, art);
                st.dialog.set(Dialog::None);
            },
            if let Some(u) = art_preview_uri(art) {
                img { src: "{u}", alt: "" }
            }
            span { "{art.name()}" }
        }
    }
}

#[component]
pub fn UpdatesDialog() -> Element {
    let mut st = use_context::<AppState>();
    let target = platform::update_target();
    use_hook(|| {
        if st.latest.peek().is_none() {
            st.check_updates(false);
        }
    });
    let latest = st.latest.read().clone();
    let newer = latest.as_ref().map(|r| biodata_core::update::is_newer(&r.tag, platform::VERSION)).unwrap_or(false);
    let dl = st.upd_dl.read().clone();
    let pct = dl.trim_start_matches("downloading:").to_string();
    let busy = *st.upd_busy.read();
    let msg = st.upd_msg.read().clone();
    let notes: String = latest.as_ref().map(|r| r.notes.chars().take(700).collect()).unwrap_or_default();
    let (url, name, page) = latest
        .as_ref()
        .map(|r| (r.asset_url.clone(), r.asset_name.clone().unwrap_or_default(), r.page.clone()))
        .unwrap_or_default();

    rsx! {
        Modal { title: "Updates", wide: false,
            div { class: "upd",
                p { class: "updver", "Installed version: ", b { "{platform::VERSION}" }, " · {target}" }
                if busy { p { "Checking…" } } else if !msg.is_empty() { p { "{msg}" } } else if latest.is_some() && !newer { p { "You're up to date." } }
                if newer && !notes.is_empty() {
                    details { summary { "What's new" } pre { class: "notes", "{notes}" } }
                }

                if newer {
                    match target {
                        "android" => rsx! {
                            if dl.starts_with("downloading") {
                                p { class: "sub", "Downloading… {pct}%" }
                            } else if dl == "ready" {
                                button { class: "btn primary wide", onclick: move |_| {
                                    spawn(async move {
                                        match platform::android_call("installUpdate", "[]").await.as_deref() {
                                            Some("ok") => {}
                                            Some("needs_permission") => st.upd_msg.set("Android needs your OK first: on the screen that opened, allow \"Install unknown apps\" for Vivah Biodata, come back and tap Install again.".into()),
                                            other => st.upd_msg.set(format!("Couldn't open the installer ({}).", other.unwrap_or("unavailable"))),
                                        }
                                    });
                                }, "Install update" }
                            } else if let Some(u) = url.clone() {
                                button { class: "btn primary wide", onclick: move |_| st.start_download(u.clone()),
                                    if dl == "failed" { "Try the download again" } else { "Download update" } }
                            }
                        },
                        "web" => rsx! {
                            button { class: "btn primary wide", onclick: move |_| { spawn(async move { platform::reload_fresh().await; }); }, "Reload to get the newest version" }
                        },
                        _ => rsx! {
                            if let Some(u) = url.clone() {
                                button { class: "btn primary wide", onclick: move |_| {
                                    let u = u.clone();
                                    spawn(async move { if !platform::open_url(u).await { st.upd_msg.set("Couldn't open the browser.".into()); } });
                                }, "Download {name}" }
                                p { class: "sub", "Run the downloaded file to update. Your saved biodatas are kept." }
                            }
                        },
                    }
                } else if target == "web" {
                    button { class: "btn wide", onclick: move |_| { spawn(async move { platform::reload_fresh().await; }); }, "Reload the website (clear cached copy)" }
                }

                button { class: "btn wide", disabled: busy, onclick: move |_| st.check_updates(false), "Check for updates" }

                if target == "android" {
                    div { class: "updset",
                        label { class: "consent-toggle",
                            input { r#type: "checkbox", checked: *st.auto_update.read(), onchange: move |e| { st.auto_update.set(e.checked()); st.save_update_settings(); } }
                            " Download updates automatically in the background"
                        }
                        label { class: "consent-toggle",
                            input { r#type: "checkbox", checked: *st.wifi_only.read(), onchange: move |e| { st.wifi_only.set(e.checked()); st.save_update_settings(); } }
                            " Only on Wi-Fi (saves mobile data)"
                        }
                        p { class: "sub", "Android always asks you to confirm an installation, so the last tap (Install) is yours. With automatic updates on, the app checks about once a day, even when it isn't open, and downloads the update ready for that tap." }
                    }
                }
                button {
                    class: "btn wide",
                    onclick: move |_| {
                        spawn(async move {
                            let ok = platform::share(
                                "Vivah Biodata Maker".into(),
                                format!("Make a professional matrimonial biodata for free. Download the app: {}", platform::DOWNLOAD_PAGE),
                            ).await;
                            if !ok { st.say(format!("Share this link: {}", platform::DOWNLOAD_PAGE)); }
                        });
                    },
                    "🔗 Share the app (download link)"
                }
                if !page.is_empty() {
                    button { class: "btn wide", onclick: move |_| { let p = page.clone(); spawn(async move { platform::open_url(p).await; }); }, "All releases & downloads" }
                }
            }
        }
    }
}
