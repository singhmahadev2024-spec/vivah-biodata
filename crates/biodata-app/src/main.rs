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

/// The window / task-bar icon (the same Ganesha emblem as the app icon).
#[cfg(feature = "desktop")]
fn window_icon() -> Option<dioxus::desktop::tao::window::Icon> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(include_bytes!("../assets/icon.png").as_slice())).read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let ch = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        _ => return None,
    };
    let step = (info.width / 256).max(1) as usize; // 1024 px -> 256 px, nearest neighbour
    let (w, h) = (info.width as usize / step, info.height as usize / step);
    let mut rgba = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            let i = (y * step * info.width as usize + x * step) * ch;
            rgba.extend_from_slice(&[buf[i], buf[i + 1], buf[i + 2], if ch == 4 { buf[i + 3] } else { 255 }]);
        }
    }
    dioxus::desktop::tao::window::Icon::from_rgba(rgba, w as u32, h as u32).ok()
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
                        .with_window_icon(window_icon())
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
        platform::apply_theme(&platform::ls_get("vivah_theme").await.unwrap_or_else(|| "auto".into()), false);
        st.load_update_settings().await;
        if platform::analytics_url().is_some() {
            st.consent.set(platform::get_consent().await);
            st.track("app_open", serde_json::json!({}));
        }
    });

    // Android home-screen shortcuts ("New biodata", "My biodatas", "Share app"): handled when the app opens or comes back.
    use_future(move || async move {
        if platform::update_target() != "android" {
            return;
        }
        loop {
            if let Some(a) = platform::launch_action().await {
                match a.as_str() {
                    "new" => {
                        st.bio.set(Biodata::default());
                        st.tab.set(state::Tab::Edit);
                        st.say("New biodata.");
                    }
                    "saved" => st.dialog.set(state::Dialog::Library),
                    "share" => st.dialog.set(state::Dialog::Share),
                    _ => {}
                }
            }
            platform::sleep_ms(1500).await;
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
            document::Link { rel: "icon", r#type: "image/png", href: "icon-192.png" }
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
                Dialog::Saved => rsx! { views::share::SavedDialog {} },
                Dialog::Share => rsx! { views::share::ShareDialog {} },
                Dialog::Settings => rsx! { views::settings::SettingsDialog {} },
                Dialog::ArtBrowser(top) => rsx! { dialogs::ArtBrowserDialog { top } },
            }
        }
    }
}
