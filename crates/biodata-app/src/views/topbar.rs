use crate::platform;
use crate::state::{AppState, Dialog, Tab};
use biodata_core::{sample, Biodata};
use dioxus::prelude::*;

#[component]
pub fn TopBar() -> Element {
    let mut st = use_context::<AppState>();
    let t = crate::ui_text::ui(st.language());
    rsx! {
        div { class: "topbar",
            span { class: "brand", "🪔 Vivah Biodata Maker" }
            if !st.status.read().is_empty() {
                span { class: "status", "{st.status}" }
            }
            button {
                class: "btn",
                title: "{t.undo}",
                disabled: !st.can_undo(),
                onclick: move |_| {
                    st.undo();
                    st.track("undo", serde_json::json!({}));
                },
                "↶"
            }
            button {
                class: "btn",
                title: "{t.redo}",
                disabled: !st.can_redo(),
                onclick: move |_| {
                    st.redo();
                    st.track("redo", serde_json::json!({}));
                },
                "↷"
            }
            button {
                class: "btn",
                title: "Fill the form with an example",
                onclick: move |_| {
                    st.bio.set(sample());
                    st.track("sample_loaded", serde_json::json!({}));
                    st.say("Sample loaded.");
                },
                "{t.sample}"
            }
            button {
                class: if *st.confirm_clear.read() { "btn danger" } else { "btn" },
                onclick: move |_| {
                    if *st.confirm_clear.read() {
                        st.bio.set(Biodata::default());
                        st.track("cleared", serde_json::json!({}));
                        st.confirm_clear.set(false);
                        st.say("Cleared.");
                    } else {
                        st.confirm_clear.set(true);
                    }
                },
                if *st.confirm_clear.read() { "{t.clear_confirm}" } else { "{t.clear}" }
            }
            button {
                class: "btn",
                title: "Load a saved .json backup",
                onclick: move |_| {
                    spawn(async move {
                        if let Some(s) = platform::pick_json().await {
                            match Biodata::from_json(&s) {
                                Ok(b) => {
                                    st.bio.set(b);
                                    st.say("Biodata opened.");
                                }
                                Err(e) => st.say(format!("Open failed: {e}")),
                            }
                        }
                    });
                },
                "{t.open}"
            }
            button {
                class: "btn",
                title: "Show the biodata as it will look",
                onclick: move |_| {
                    st.tab.set(Tab::Preview);
                    st.track("preview_opened", serde_json::json!({}));
                },
                "👁 Preview"
            }
            button {
                class: "btn",
                title: "Print the biodata (or save it as PDF from the print dialog)",
                onclick: move |_| st.print_now(),
                "🖨 Print"
            }
            button { class: "btn", title: "Theme, backup, app lock", onclick: move |_| st.dialog.set(Dialog::Settings), "⚙ Settings" }
            // the website updates itself; only the installed apps have an Updates button
            if !cfg!(feature = "web") {
                button { class: "btn", title: "Check for updates", onclick: move |_| st.dialog.set(Dialog::Updates), "⟳ Updates" }
            }
            button { class: "btn", onclick: move |_| st.dialog.set(Dialog::Library), "{t.library}" }
            button { class: "btn", onclick: move |_| st.dialog.set(Dialog::Templates), "{t.templates}" }
            button { class: "btn primary", onclick: move |_| st.dialog.set(Dialog::Save), "{t.save_share}" }
        }
    }
}
