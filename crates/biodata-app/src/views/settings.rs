//! Settings: colour theme (all platforms), backup & restore of every saved biodata, and on Android
//! the optional app lock and daily reminder.

use super::widgets::Modal;
use crate::platform;
use crate::state::{AppState, LibraryEntry};
use dioxus::prelude::*;

#[derive(serde::Serialize, serde::Deserialize)]
struct Backup {
    vivah_backup: u32,
    library: Vec<LibraryEntry>,
}

/// Merges a backup file into the library: entries whose id already exists are kept as they are.
fn merge(existing: &[LibraryEntry], text: &str) -> Result<(Vec<LibraryEntry>, usize), String> {
    let b: Backup = serde_json::from_str(text).map_err(|_| "That isn't a Vivah backup file.".to_string())?;
    if b.vivah_backup != 1 {
        return Err("That backup is from a newer version of the app.".into());
    }
    let mut all = existing.to_vec();
    let mut added = 0;
    for e in b.library {
        if !all.iter().any(|x| x.id == e.id) {
            all.push(e);
            added += 1;
        }
    }
    Ok((all, added))
}

#[component]
pub fn SettingsDialog() -> Element {
    let mut st = use_context::<AppState>();
    let android = platform::update_target() == "android";
    let mut theme = use_signal(|| "auto".to_string());
    let mut lock = use_signal(|| false);
    let mut lock_ok = use_signal(|| true);
    let mut remind = use_signal(|| false);
    let mut hour = use_signal(|| 20u32);
    let mut msg = use_signal(String::new);

    use_future(move || async move {
        theme.set(platform::ls_get("vivah_theme").await.unwrap_or_else(|| "auto".into()));
        if android {
            lock.set(platform::android_call("lockEnabled", "[]").await.as_deref() == Some("yes"));
            lock_ok.set(platform::android_call("lockSupported", "[]").await.as_deref() == Some("yes"));
            if let Some(h) = platform::android_call("reminderHour", "[]").await.and_then(|v| v.parse().ok()) {
                hour.set(h);
            }
            remind.set(platform::ls_get("vivah_remind").await.as_deref() == Some("1"));
        }
    });

    let cur = theme.read().clone();
    let count = st.library.read().len();
    rsx! {
        Modal { title: "Settings", wide: false,
            p { class: "sethead", "Look" }
            div { class: "setrow",
                div { b { "Colour theme" } small { "Auto follows your phone or browser" } }
                div { class: "seg",
                    for (id , label) in [("auto", "Auto"), ("light", "Light"), ("dark", "Dark")] {
                        button { class: if cur == id { "on" } else { "" }, onclick: move |_| {
                            theme.set(id.to_string());
                            platform::apply_theme(id, true);
                        }, "{label}" }
                    }
                }
            }

            p { class: "sethead", "Backup" }
            div { class: "setrow",
                div { b { "Back up all biodatas" } small { "{count} saved · one file you can keep or move to a new phone" } }
                button { class: "btn dark", onclick: move |_| {
                    let b = Backup { vivah_backup: 1, library: st.library.read().clone() };
                    let json = serde_json::to_string_pretty(&b).unwrap_or_default();
                    spawn(async move {
                        let r = platform::download("Vivah-Biodata-backup.json", "application/json", json).await;
                        msg.set(r);
                    });
                }, "Back up" }
            }
            div { class: "setrow",
                div { b { "Restore from a backup" } small { "Adds the biodatas from a backup file; nothing is overwritten" } }
                button { class: "btn dark", onclick: move |_| {
                    spawn(async move {
                        if let Some(text) = platform::pick_json().await {
                            let existing = st.library.read().clone();
                            match merge(&existing, &text) {
                                Ok((all, added)) => {
                                    st.library.set(all);
                                    st.persist_library();
                                    msg.set(format!("Restored {added} biodata{}.", if added == 1 { "" } else { "s" }));
                                }
                                Err(e) => msg.set(e),
                            }
                        }
                    });
                }, "Restore" }
            }

            if android {
                p { class: "sethead", "Phone" }
                div { class: "setrow",
                    div { b { "App lock" } small { if *lock_ok.read() { "Ask for your fingerprint, PIN or pattern when opening the app" } else { "Set a screen lock in Android settings first" } } }
                    input { r#type: "checkbox", checked: *lock.read(), disabled: !*lock_ok.read(), onchange: move |e| {
                        let on = e.checked();
                        spawn(async move {
                            let r = platform::android_call("setLock", &format!("[{on}]")).await.unwrap_or_default();
                            lock.set(r == "yes");
                            msg.set(match r.as_str() {
                                "nolock" => "Set a screen lock (PIN, pattern or fingerprint) in Android settings first.".into(),
                                "yes" => "App lock is on. It asks again after the app has been away for 30 seconds.".into(),
                                _ => "App lock is off.".into(),
                            });
                        });
                    } }
                }
                div { class: "setrow",
                    div { b { "Daily reminder" } small { "A notification to finish or update your biodata" } }
                    input { r#type: "checkbox", checked: *remind.read(), onchange: move |e| {
                        let on = e.checked();
                        let h = *hour.peek();
                        remind.set(on);
                        platform::ls_set("vivah_remind", if on { "1" } else { "0" });
                        spawn(async move {
                            let _ = platform::android_call("setReminder", &format!("[{on},{h}]")).await;
                            msg.set(if on { format!("Reminder set for {h}:00 every day.") } else { "Reminder is off.".into() });
                        });
                    } }
                }
                if *remind.read() {
                    div { class: "setrow",
                        div { b { "Reminder time" } }
                        select { value: "{hour}", onchange: move |e| {
                            if let Ok(h) = e.value().parse::<u32>() {
                                hour.set(h);
                                spawn(async move { let _ = platform::android_call("setReminder", &format!("[true,{h}]")).await; });
                                msg.set(format!("Reminder set for {h}:00 every day."));
                            }
                        },
                            for h in [8u32, 9, 12, 17, 18, 19, 20, 21] {
                                option { value: "{h}", selected: *hour.read() == h, "{h}:00" }
                            }
                        }
                    }
                }
                p { class: "setmsg", "Tip: press and hold the app icon on your home screen for quick actions – New biodata, My biodatas and Share app." }
            }
            if !msg.read().is_empty() { p { class: "setmsg", b { "{msg}" } } }
        }
    }
}
