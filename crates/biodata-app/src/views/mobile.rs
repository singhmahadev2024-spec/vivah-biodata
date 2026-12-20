//! Android-style shell for narrow screens: top app bar, navigation drawer and bottom navigation.
//! (Wide screens keep the desktop top bar; CSS decides which one is visible.)

use crate::platform;
use crate::state::{AppState, Dialog, Tab};
use biodata_core::{sample, Biodata};
use dioxus::prelude::*;

/// Simple 24×24 line icons (stroke = current colour).
#[component]
pub fn Icon(name: &'static str, #[props(default = 24)] size: u32) -> Element {
    let d = match name {
        "menu" => "M4 6h16M4 12h16M4 18h16",
        "edit" => "M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z",
        "eye" => "M1 12s4-8 11-8 11 8 11 8-4 8-11 8S1 12 1 12ZM9 12a3 3 0 1 0 6 0 3 3 0 1 0-6 0",
        "share" => "M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8M16 6l-4-4-4 4M12 2v13",
        "print" => "M6 9V2h12v7M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v8H6z",
        "save" => "M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4M7 10l5 5 5-5M12 15V3",
        "layout" => "M3 3h7v9H3zM14 3h7v5h-7zM14 12h7v9h-7zM3 16h7v5H3z",
        "folder" => "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z",
        "undo" => "M3 7v6h6M3 13a9 9 0 1 0 3-7.7L3 8",
        "redo" => "M21 7v6h-6M21 13a9 9 0 1 1-3-7.7L21 8",
        "file" => "M14 3H6a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V9zM14 3v6h6",
        "sparkle" => "M12 3l2.5 6 6.5.5-5 4.3 1.6 6.4L12 16.8 6.4 20.2 8 13.8 3 9.5 9.5 9z",
        "trash" => "M3 6h18M8 6V4h8v2M6 6l1 14h10l1-14M10 10v6M14 10v6",
        "info" => "M3 12a9 9 0 1 0 18 0 9 9 0 1 0-18 0M12 16v-4M12 8h.01",
        "chart" => "M18 20V10M12 20V4M6 20v-6",
        "refresh" => "M21 12a9 9 0 1 1-3-6.7L21 8M21 3v5h-5",
        "close" => "M6 6l12 12M18 6L6 18",
        _ => "",
    };
    rsx! {
        svg {
            width: "{size}", height: "{size}", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "2", stroke_linecap: "round", stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d }
        }
    }
}

/// Top app bar: menu button, title, undo / redo, print and save.
#[component]
pub fn AppBar() -> Element {
    let mut st = use_context::<AppState>();
    let t = crate::ui_text::ui(st.language());
    let title = match *st.tab.read() {
        Tab::Edit => t.edit,
        Tab::Preview => t.preview,
    };
    rsx! {
        header { class: "appbar",
            button { class: "ib", "aria-label": "Menu", onclick: move |_| st.drawer.set(true), Icon { name: "menu" } }
            div { class: "ttl",
                b { "{title}" }
                if !st.status.read().is_empty() { small { "{st.status}" } }
            }
            button { class: "ib", "aria-label": "Undo", disabled: !st.can_undo(), onclick: move |_| st.undo(), Icon { name: "undo" } }
            button { class: "ib", "aria-label": "Redo", disabled: !st.can_redo(), onclick: move |_| st.redo(), Icon { name: "redo" } }
            button { class: "ib", "aria-label": "Print", onclick: move |_| st.print_now(), Icon { name: "print" } }
        }
    }
}

#[component]
fn DrawerItem(icon: &'static str, label: &'static str, onclick: EventHandler<()>) -> Element {
    rsx! {
        button { class: "di", onclick: move |_| onclick.call(()),
            Icon { name: icon }
            span { "{label}" }
        }
    }
}

/// Navigation drawer (the "aside bar").
#[component]
pub fn Drawer() -> Element {
    let mut st = use_context::<AppState>();
    let open = *st.drawer.read();
    let mut go = move |d: Dialog| {
        st.drawer.set(false);
        st.dialog.set(d);
    };
    rsx! {
        div { class: if open { "scrim on" } else { "scrim" }, onclick: move |_| st.drawer.set(false) }
        aside { class: if open { "drawer on" } else { "drawer" }, "aria-hidden": if open { "false" } else { "true" },
            div { class: "dh",
                span { class: "logo", "🪔" }
                div { b { "Vivah Biodata" } small { "Matrimonial biodata maker" } }
                button { class: "ib", "aria-label": "Close menu", onclick: move |_| st.drawer.set(false), Icon { name: "close" } }
            }
            nav { class: "dn",
                DrawerItem { icon: "edit", label: "Edit biodata", onclick: move |_| { st.drawer.set(false); st.tab.set(Tab::Edit); } }
                DrawerItem { icon: "eye", label: "Preview", onclick: move |_| { st.drawer.set(false); st.tab.set(Tab::Preview); } }
                DrawerItem { icon: "layout", label: "Templates", onclick: move |_| go(Dialog::Templates) }
                DrawerItem { icon: "save", label: "Save & share", onclick: move |_| go(Dialog::Save) }
                DrawerItem { icon: "share", label: "Share (WhatsApp, Telegram…)", onclick: move |_| go(Dialog::Share) }
                DrawerItem { icon: "print", label: "Print", onclick: move |_| { st.drawer.set(false); st.print_now(); } }
                if !cfg!(feature = "web") {
                    DrawerItem { icon: "refresh", label: "Updates", onclick: move |_| go(Dialog::Updates) }
                }
                DrawerItem { icon: "sparkle", label: "Settings (theme, lock, backup)", onclick: move |_| go(Dialog::Settings) }
                div { class: "dsep" }
                DrawerItem { icon: "folder", label: "My saved biodatas", onclick: move |_| go(Dialog::Library) }
                DrawerItem { icon: "file", label: "Open a backup file", onclick: move |_| {
                    st.drawer.set(false);
                    spawn(async move {
                        if let Some(s) = platform::pick_json().await {
                            match Biodata::from_json(&s) {
                                Ok(b) => { st.bio.set(b); st.say("Biodata opened."); }
                                Err(e) => st.say(format!("Open failed: {e}")),
                            }
                        }
                    });
                } }
                DrawerItem { icon: "sparkle", label: "Fill with a sample", onclick: move |_| {
                    st.drawer.set(false);
                    st.bio.set(sample());
                    st.say("Sample loaded.");
                } }
                DrawerItem { icon: "trash", label: "Clear the form", onclick: move |_| {
                    st.drawer.set(false);
                    st.bio.set(Biodata::default());
                    st.say("Cleared – use Undo to bring it back.");
                } }
                div { class: "dsep" }
                super::consent::ConsentToggle {}
                p { class: "dfoot", "v{VERSION} · MIT OR GPL-3.0" }
            }
        }
    }
}

/// Bottom navigation: the four things people do most.
#[component]
pub fn BottomNav() -> Element {
    let mut st = use_context::<AppState>();
    let tab = *st.tab.read();
    let t = crate::ui_text::ui(st.language());
    rsx! {
        nav { class: "bottomnav",
            button { class: if tab == Tab::Edit { "on" } else { "" }, onclick: move |_| st.tab.set(Tab::Edit),
                Icon { name: "edit" } span { "{t.edit}" } }
            button { class: if tab == Tab::Preview { "on" } else { "" }, onclick: move |_| st.tab.set(Tab::Preview),
                Icon { name: "eye" } span { "{t.preview}" } }
            button { onclick: move |_| st.dialog.set(Dialog::Templates),
                Icon { name: "layout" } span { "{t.templates}" } }
            button { onclick: move |_| st.dialog.set(Dialog::Save),
                Icon { name: "save" } span { "{t.save_share}" } }
        }
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
