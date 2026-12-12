//! Opt-in usage statistics banner. Only shown when the build has an analytics server configured.
use crate::{platform, state::AppState};
use dioxus::prelude::*;

#[component]
pub fn ConsentBanner() -> Element {
    let mut st = use_context::<AppState>();
    if platform::analytics_url().is_none() || !*st.loaded.read() || st.consent.read().is_some() {
        return rsx! {};
    }
    rsx! {
        div { class: "consent", role: "dialog", "aria-label": "Usage statistics",
            p {
                "Help improve this app? Share anonymous usage statistics (which templates and "
                "features are used, never your biodata). Data is deleted automatically after 7 days."
            }
            div { class: "consent-btns",
                button { class: "btn", onclick: move |_| {
                    platform::set_consent(false);
                    st.consent.set(Some(false));
                }, "No thanks" }
                button { class: "btn primary", onclick: move |_| {
                    platform::set_consent(true);
                    st.consent.set(Some(true));
                    st.track("app_open", serde_json::json!({}));
                }, "Allow" }
            }
        }
    }
}

/// Small toggle for the editor's settings card.
#[component]
pub fn ConsentToggle() -> Element {
    let mut st = use_context::<AppState>();
    if platform::analytics_url().is_none() {
        return rsx! {};
    }
    let on = *st.consent.read() == Some(true);
    rsx! {
        label { class: "consent-toggle",
            input { r#type: "checkbox", checked: on, onchange: move |e| {
                let v = e.checked();
                platform::set_consent(v);
                st.consent.set(Some(v));
            } }
            " Share anonymous usage statistics"
        }
    }
}
