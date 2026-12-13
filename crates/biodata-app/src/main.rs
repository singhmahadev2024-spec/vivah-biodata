//! Vivah Biodata Maker – one Rust codebase for web, desktop and Android.
//!
//! Layers (dependencies point downwards only):
//!   `views/`    Dioxus components – no browser code, no business rules
//!   `state.rs`  view-model: signals and the actions views call
//!   `platform`  adapters for storage, files, print, share (the only place with JS)
//!   `biodata-core`  domain: model, validation, templates, rendering, translit

mod platform;
mod state;
mod thumbs;
mod ui_text;
mod ui_text_more;
mod views;

use biodata_core::Biodata;
use dioxus::prelude::*;
use state::{AppState, Dialog, Tab};
use views::{dialogs, editor::Editor, gallery::Gallery, preview::Preview, topbar::TopBar};

const CSS: &str = include_str!("style.css");

/// Desktop window size; `VIVAH_WINDOW=480x860` previews the phone layout on a computer.
#[cfg(feature = "desktop")]
fn window_size() -> (f64, f64) {
    std::env::var("VIVAH_WINDOW")
        .ok()
        .and_then(|v| {
            let (w, h) = v.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1280.0, 860.0))
}

fn main() {
    dioxus::LaunchBuilder::new()
        .with_cfg(desktop! {
            dioxus::desktop::Config::new()
                .with_menu(None)
                .with_window(
                    dioxus::desktop::WindowBuilder::new()
                        .with_title("Vivah – Matrimonial Biodata Maker")
                        .with_inner_size({ let (w, h) = window_size(); dioxus::desktop::LogicalSize::new(w, h) })
                        .with_min_inner_size(dioxus::desktop::LogicalSize::new(320.0, 480.0)),
                )
        })
        .launch(App);
}

#[component]
fn App() -> Element {
    let state = AppState::new();
    let mut st = use_context_provider(|| state);

    // Restore the date, the autosaved draft and the library once at startup.
    use_future(move || async move {
        let boot = platform::boot().await;
        st.today.set(boot.today);
        if !boot.draft.is_empty() {
            if let Ok(b) = Biodata::from_json(&boot.draft) {
                st.bio.set(b);
            }
        }
        if let Ok(l) = serde_json::from_str(&boot.library) {
            st.library.set(l);
        }
        st.reset_history();
        st.loaded.set(true);
        platform::lock_zoom();
        st.load_update_settings().await;
        if platform::analytics_url().is_some() {
            st.consent.set(platform::get_consent().await);
            st.track("app_open", serde_json::json!({}));
        }
    });

    // Autosave and undo bookkeeping on every change (only after the draft has been restored).
    use_effect(move || {
        let snapshot = st.bio.read().to_json();
        if *st.loaded.read() {
            platform::save_draft(snapshot);
            st.record_edit();
        }
    });

    let tab = *st.tab.read();
    let dialog = *st.dialog.read();
    rsx! {
        style { "{CSS}" }
        if cfg!(feature = "web") {
            // Makes the website installable on phones ("Add to Home screen" / "Install app").
            document::Link { rel: "manifest", href: "manifest.webmanifest" }
            document::Link { rel: "apple-touch-icon", href: "icon-192.png" }
            document::Meta { name: "theme-color", content: "#7a1f1f" }
        }
        div { class: "app",
            TopBar {}
            views::mobile::AppBar {}
            div { class: "main",
                div { id: "pane-edit", class: if tab == Tab::Edit { "pane" } else { "pane off" }, Editor {} }
                div { id: "pane-preview", class: if tab == Tab::Preview { "pane" } else { "pane off" }, Preview {} }
            }
            views::mobile::BottomNav {}
            views::mobile::Drawer {}
            views::consent::ConsentBanner {}
            match dialog {
                Dialog::None => rsx! {},
                Dialog::Templates => rsx! { Gallery {} },
                Dialog::Save => rsx! { dialogs::SaveDialog {} },
                Dialog::Library => rsx! { dialogs::LibraryDialog {} },
                Dialog::Updates => rsx! { dialogs::UpdatesDialog {} },
                Dialog::ArtBrowser(top) => rsx! { dialogs::ArtBrowserDialog { top } },
            }
        }
    }
}
