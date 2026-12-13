//! Android-style shell for narrow screens: top app bar, navigation drawer and bottom navigation.
//! (Wide screens keep the desktop top bar; CSS decides which one is visible.)

use crate::platform;
use crate::state::{AppState, Dialog, Tab};
use biodata_core::{sample, Biodata};
use dioxus::prelude::*;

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
            button { class: "tb", "aria-label": "Menu", onclick: move |_| st.drawer.set(true), "Menu" }
            div { class: "ttl",
                b { "{title}" }
                if !st.status.read().is_empty() { small { "{st.status}" } }
            }
            button { class: "tb", disabled: !st.can_undo(), onclick: move |_| st.undo(), "Undo" }
            button { class: "tb", disabled: !st.can_redo(), onclick: move |_| st.redo(), "Redo" }
            button { class: "tb", onclick: move |_| st.print_now(), "Print" }
        }
    }
}

#[component]
fn DrawerItem(label: &'static str, onclick: EventHandler<()>) -> Element {
    rsx! {
        button { class: "di", onclick: move |_| onclick.call(()), "{label}" }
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
                div { b { "Vivah Biodata" } small { "Matrimonial biodata maker" } }
                button { class: "tb", "aria-label": "Close menu", onclick: move |_| st.drawer.set(false), "Close" }
            }
            nav { class: "dn",
                DrawerItem { label: "Edit biodata", onclick: move |_| { st.drawer.set(false); st.tab.set(Tab::Edit); } }
                DrawerItem { label: "Preview", onclick: move |_| { st.drawer.set(false); st.tab.set(Tab::Preview); } }
                DrawerItem { label: "Templates", onclick: move |_| go(Dialog::Templates) }
                DrawerItem { label: "Save & share", onclick: move |_| go(Dialog::Save) }
                DrawerItem { label: "Print", onclick: move |_| { st.drawer.set(false); st.print_now(); } }
                DrawerItem { label: "Updates", onclick: move |_| go(Dialog::Updates) }
                div { class: "dsep" }
                DrawerItem { label: "My saved biodatas", onclick: move |_| go(Dialog::Library) }
                DrawerItem { label: "Open a backup file", onclick: move |_| {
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
                DrawerItem { label: "Fill with a sample", onclick: move |_| {
                    st.drawer.set(false);
                    st.bio.set(sample());
                    st.say("Sample loaded.");
                } }
                DrawerItem { label: "Clear the form", onclick: move |_| {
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
            button { class: if tab == Tab::Edit { "on" } else { "" }, onclick: move |_| st.tab.set(Tab::Edit), "{t.edit}" }
            button { class: if tab == Tab::Preview { "on" } else { "" }, onclick: move |_| st.tab.set(Tab::Preview), "{t.preview}" }
            button { onclick: move |_| st.dialog.set(Dialog::Templates), "{t.templates}" }
            button { onclick: move |_| st.dialog.set(Dialog::Save), "{t.save_share}" }
        }
    }
}

const VERSION: &str = env!("CARGO_PKG_VERSION");
