//! "Saved to …" confirmation and the "Share" dialog (PDF or text → WhatsApp, Telegram, e-mail, SMS…).

use super::dialogs::Choice;
use super::widgets::Modal;
use crate::platform;
use crate::state::{AppState, Dialog, PdfNext};
use biodata_core::render_text;
use dioxus::prelude::*;

fn mime_of(place: &str) -> &'static str {
    let p = place.to_lowercase();
    if p.ends_with(".pdf") {
        "application/pdf"
    } else if p.ends_with(".png") {
        "image/png"
    } else if p.ends_with(".html") {
        "text/html"
    } else if p.ends_with(".json") {
        "application/json"
    } else {
        "text/plain"
    }
}

/// Shown on Android after any file was saved: where it is, plus Open / Share.
#[component]
pub fn SavedDialog() -> Element {
    let mut st = use_context::<AppState>();
    let Some(saved) = st.saved.read().clone() else {
        return rsx! {};
    };
    let mime = mime_of(&saved.place);
    let can_share = !saved.uri.is_empty();
    let uri_open = saved.uri.clone();
    let uri_share = saved.uri.clone();
    let uri_wa = saved.uri.clone();
    let uri_tg = saved.uri.clone();
    let is_pdf = mime == "application/pdf";
    rsx! {
        Modal { title: "Saved ✓", wide: false,
            div { class: "saved",
                p { "Your file is saved in your phone's Downloads folder:" }
                code { class: "savedpath", "{saved.place}" }
                p { class: "hint", "A notification with this location was also added – tap it any time to open the file." }
                if can_share {
                    div { class: "saved-actions",
                        button { class: "btn primary",
                            onclick: move |_| {
                                let u = uri_open.clone();
                                spawn(async move {
                                    if !platform::open_file(&u, mime).await {
                                        st.say("No app on this phone can open this file.");
                                    }
                                });
                            },
                            "Open"
                        }
                        button { class: "btn",
                            onclick: move |_| {
                                let u = uri_share.clone();
                                spawn(async move {
                                    let ok = platform::share_file(&u, mime, "Biodata", "", "").await;
                                    if !ok { st.say("Sharing isn't available here."); }
                                });
                            },
                            "Share…"
                        }
                        if is_pdf {
                            button { class: "btn",
                                onclick: move |_| {
                                    let u = uri_wa.clone();
                                    spawn(async move { platform::share_file(&u, mime, "Biodata", "", "com.whatsapp").await; });
                                },
                                "WhatsApp"
                            }
                            button { class: "btn",
                                onclick: move |_| {
                                    let u = uri_tg.clone();
                                    spawn(async move { platform::share_file(&u, mime, "Biodata", "", "org.telegram.messenger").await; });
                                },
                                "Telegram"
                            }
                        }
                    }
                }
                div { class: "saved-actions",
                    button { class: "btn", onclick: move |_| st.dialog.set(Dialog::None), "Done" }
                }
            }
        }
    }
}

/// Send the biodata to people: as a PDF file or as text, on the usual social / messaging apps.
#[component]
pub fn ShareDialog() -> Element {
    let st = use_context::<AppState>();
    let android = platform::update_target() == "android";
    let text = move || render_text(&st.bio.read(), st.today.read().as_ref());
    let title = move || {
        let n = st.bio.read().personal.full_name.trim().to_string();
        if n.is_empty() { "Biodata".to_string() } else { format!("Biodata – {n}") }
    };
    let tail = move || format!("{}\n\nMade with Vivah Biodata Maker: {}", text(), platform::DOWNLOAD_PAGE);

    rsx! {
        Modal { title: "Share your biodata", wide: true,
            h3 { class: "sharehead", "As a PDF file" }
            div { class: "optgrid",
                Choice {
                    icon: "📤", kind: "pdf_share", title: "Share PDF…",
                    desc: "Opens the share sheet: any chat, social or mail app on this device.",
                    onclick: move |_| st.make_pdf(PdfNext::Share("")),
                }
                if android {
                    Choice {
                        icon: "💬", kind: "pdf_whatsapp", title: "PDF → WhatsApp",
                        desc: "Pick a contact or group in WhatsApp and send the PDF.",
                        onclick: move |_| st.make_pdf(PdfNext::Share("com.whatsapp")),
                    }
                    Choice {
                        icon: "✈️", kind: "pdf_telegram", title: "PDF → Telegram",
                        desc: "Send the PDF to a Telegram chat or channel.",
                        onclick: move |_| st.make_pdf(PdfNext::Share("org.telegram.messenger")),
                    }
                    Choice {
                        icon: "🗨️", kind: "pdf_messenger", title: "PDF → Messenger",
                        desc: "Send the PDF in Facebook Messenger.",
                        onclick: move |_| st.make_pdf(PdfNext::Share("com.facebook.orca")),
                    }
                    Choice {
                        icon: "✉️", kind: "pdf_gmail", title: "PDF → Gmail",
                        desc: "Attach the PDF to a new e-mail.",
                        onclick: move |_| st.make_pdf(PdfNext::Share("com.google.android.gm")),
                    }
                }
            }
            h3 { class: "sharehead", "As text" }
            div { class: "optgrid",
                Choice {
                    icon: "💬", kind: "whatsapp", title: "WhatsApp",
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
                    icon: "✈️", kind: "telegram", title: "Telegram",
                    desc: "Send the text version in Telegram.",
                    onclick: move |_| {
                        spawn(async move {
                            let url = format!(
                                "https://t.me/share/url?url={}&text={}",
                                platform::url_encode(platform::DOWNLOAD_PAGE),
                                platform::url_encode(&text())
                            );
                            if !platform::open_url(url).await {
                                let _ = platform::copy_text(text()).await;
                                st.say("Couldn't open Telegram – the text was copied instead.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "📱", kind: "sms", title: "SMS",
                    desc: "Start a text message with the biodata.",
                    onclick: move |_| {
                        spawn(async move {
                            let url = format!("sms:?body={}", platform::url_encode(&text()));
                            if !platform::open_url(url).await {
                                let _ = platform::copy_text(text()).await;
                                st.say("Couldn't open Messages – the text was copied instead.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "✉️", kind: "email", title: "E-mail",
                    desc: "Start an e-mail with the text version.",
                    onclick: move |_| {
                        spawn(async move {
                            let url = format!("mailto:?subject={}&body={}", platform::url_encode(&title()), platform::url_encode(&text()));
                            if !platform::open_url(url).await {
                                st.say("Couldn't open an e-mail app.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "📤", kind: "share_text", title: "More apps…",
                    desc: "Facebook, Instagram, LinkedIn, Signal… via the share sheet.",
                    onclick: move |_| {
                        spawn(async move {
                            if !platform::share(title(), tail()).await {
                                let _ = platform::copy_text(tail()).await;
                                st.say("Sharing isn't available here – the text was copied instead.");
                            }
                        });
                    },
                }
                Choice {
                    icon: "📋", kind: "copy", title: "Copy text",
                    desc: "Copy it, then paste into any app (Facebook, Instagram, LinkedIn…).",
                    onclick: move |_| {
                        spawn(async move {
                            let ok = platform::copy_text(text()).await;
                            st.say(if ok { "Copied to clipboard." } else { "Couldn't access the clipboard." });
                        });
                    },
                }
            }
        }
    }
}
