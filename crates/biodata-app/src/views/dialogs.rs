//! "Save & share" and "My biodatas" dialogs.

use super::widgets::Modal;
use crate::platform;
use crate::state::{AppState, Dialog, LibraryEntry};
use biodata_core::{render_html, render_text, Biodata};
use dioxus::prelude::*;

#[component]
fn Choice(icon: &'static str, title: &'static str, desc: &'static str, onclick: EventHandler<()>) -> Element {
    rsx! {
        button { class: "opt", onclick: move |_| onclick.call(()),
            span { class: "ico", "{icon}" }
            span { class: "ot", "{title}" }
            span { class: "od", "{desc}" }
        }
    }
}

#[component]
pub fn SaveDialog() -> Element {
    let mut st = use_context::<AppState>();
    let text = move || render_text(&st.bio.read(), st.today.read().as_ref());
    let title = move || {
        let n = st.bio.read().personal.full_name.trim().to_string();
        if n.is_empty() { "Biodata".to_string() } else { format!("Biodata – {n}") }
    };

    rsx! {
        Modal { title: "Save & share", wide: true,
            div { class: "optgrid",
                Choice {
                    icon: "🖨️", title: "Print / Save as PDF",
                    desc: "Opens the print dialog – choose “Save as PDF”.",
                    onclick: move |_| {
                        st.dialog.set(Dialog::None);
                        spawn(async move {
                            if !platform::print().await {
                                st.say("Printing isn't available here – use “Web page (.html)” and print it from a browser.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "🌐", title: "Web page (.html)",
                    desc: "One self-contained file; open and print anywhere.",
                    onclick: move |_| {
                        let b = st.bio.read().clone();
                        let t = *st.today.read();
                        platform::download(&format!("{}.html", st.file_stem()), "text/html", render_html(&b, t.as_ref()));
                        st.say("HTML downloaded.");
                    },
                }
                Choice {
                    icon: "💾", title: "Backup data (.json)",
                    desc: "Re-open later with “Open…” and keep editing.",
                    onclick: move |_| {
                        platform::download(&format!("{}.json", st.file_stem()), "application/json", st.bio.read().to_json());
                        st.say("Backup downloaded.");
                    },
                }
                Choice {
                    icon: "📄", title: "Plain text (.txt)",
                    desc: "Line by line, ready for SMS or notes.",
                    onclick: move |_| {
                        platform::download(&format!("{}.txt", st.file_stem()), "text/plain", text());
                        st.say("Text file downloaded.");
                    },
                }
                Choice {
                    icon: "📋", title: "Copy as text",
                    desc: "Copies every section, one field per line.",
                    onclick: move |_| {
                        spawn(async move {
                            let ok = platform::copy_text(text()).await;
                            st.say(if ok { "Copied to clipboard." } else { "Couldn't access the clipboard." });
                        });
                    },
                }
                Choice {
                    icon: "💬", title: "WhatsApp",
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
                    icon: "📤", title: "Share…",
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
                    icon: "✉️", title: "Email",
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
                    icon: "🗂️", title: "Save to my biodatas",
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
    let mut name = use_signal(|| {
        let n = st.bio.read().personal.full_name.trim().to_string();
        if n.is_empty() { "My biodata".to_string() } else { n }
    });
    let entries = st.library.read().clone();

    rsx! {
        Modal { title: "My biodatas", wide: false,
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
                    "Save current"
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
                            "Open"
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
