use crate::platform;
use crate::state::{AppState, Dialog};
use biodata_core::{sample, Biodata};
use dioxus::prelude::*;

#[component]
pub fn TopBar() -> Element {
    let mut st = use_context::<AppState>();
    rsx! {
        div { class: "topbar",
            span { class: "brand", "🪔 Vivah Biodata Maker" }
            if !st.status.read().is_empty() {
                span { class: "status", "{st.status}" }
            }
            button {
                class: "btn",
                title: "Fill the form with an example",
                onclick: move |_| {
                    st.bio.set(sample());
                    st.say("Sample loaded.");
                },
                "Sample"
            }
            button {
                class: if *st.confirm_clear.read() { "btn danger" } else { "btn" },
                onclick: move |_| {
                    if *st.confirm_clear.read() {
                        st.bio.set(Biodata::default());
                        st.confirm_clear.set(false);
                        st.say("Cleared.");
                    } else {
                        st.confirm_clear.set(true);
                    }
                },
                if *st.confirm_clear.read() { "Tap again to clear all" } else { "Clear" }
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
                "Open…"
            }
            button { class: "btn", onclick: move |_| st.dialog.set(Dialog::Library), "My biodatas" }
            button { class: "btn", onclick: move |_| st.dialog.set(Dialog::Templates), "Templates" }
            button { class: "btn primary", onclick: move |_| st.dialog.set(Dialog::Save), "Save & share" }
        }
    }
}
