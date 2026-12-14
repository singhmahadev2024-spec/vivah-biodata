//! Small reusable form widgets and the modal shell.

use crate::state::{AppState, Dialog};
use biodata_core::translit;
use dioxus::prelude::*;

#[component]
pub fn TextField(
    label: &'static str,
    /// Printed label in the biodata language, shown as a hint under the English one.
    #[props(default)]
    native: &'static str,
    value: String,
    oninput: EventHandler<String>,
    #[props(default)] list: &'static [&'static str],
    #[props(default)] multiline: bool,
    #[props(default)] full: bool,
    #[props(default)] placeholder: &'static str,
) -> Element {
    let st = use_context::<AppState>();
    let dl = format!("dl-{}", label.replace(|c: char| !c.is_ascii_alphanumeric(), "-"));
    let show_native = !native.is_empty() && native != label;
    // Phonetic typing: finished words (after a space, or when leaving the field)
    // are converted to the biodata language's script.
    let typed = move |v: String| {
        let out = match st.phonetic_script() {
            Some(s) if v.ends_with(char::is_whitespace) => translit::convert_text(&v, s),
            _ => v,
        };
        oninput.call(out);
    };
    let finished = move |e: FormEvent| {
        if let Some(s) = st.phonetic_script() {
            let v = e.value();
            let out = translit::convert_text(&v, s);
            if out != v {
                oninput.call(out);
            }
        }
    };
    rsx! {
        label { class: if full { "f full" } else { "f" },
            span {
                "{label}"
                if show_native {
                    em { " · {native}" }
                }
            }
            if multiline {
                textarea {
                    rows: "4",
                    dir: "auto",
                    value: "{value}",
                    placeholder: "{placeholder}",
                    oninput: move |e| typed(e.value()),
                    onchange: finished,
                }
            } else {
                input {
                    r#type: "text",
                    dir: "auto",
                    value: "{value}",
                    placeholder: "{placeholder}",
                    list: if list.is_empty() { String::new() } else { dl.clone() },
                    oninput: move |e| typed(e.value()),
                    onchange: finished,
                }
            }
            if !list.is_empty() {
                datalist { id: "{dl}",
                    for o in list.iter() {
                        option { value: "{o}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Select(
    label: &'static str,
    value: usize,
    options: Vec<&'static str>,
    onchange: EventHandler<usize>,
    #[props(default)] full: bool,
) -> Element {
    rsx! {
        label { class: if full { "f full" } else { "f" },
            span { "{label}" }
            select {
                value: "{value}",
                onchange: move |e| {
                    if let Ok(i) = e.value().parse::<usize>() {
                        onchange.call(i);
                    }
                },
                for (i, o) in options.iter().enumerate() {
                    option { value: "{i}", selected: i == value, "{o}" }
                }
            }
        }
    }
}

#[component]
pub fn Card(title: &'static str, #[props(default)] open: bool, children: Element) -> Element {
    rsx! {
        details { class: "card", open,
            summary { "{title}" }
            div { class: "body", {children} }
        }
    }
}

#[component]
pub fn Modal(title: &'static str, wide: bool, children: Element) -> Element {
    let mut st = use_context::<AppState>();
    rsx! {
        div { class: "backdrop", onclick: move |_| st.dialog.set(Dialog::None),
            div {
                class: if wide { "modal wide" } else { "modal" },
                role: "dialog",
                onclick: move |e| e.stop_propagation(),
                div { class: "modal-head",
                    h2 { "{title}" }
                    button {
                        class: "x",
                        title: "Close",
                        onclick: move |_| st.dialog.set(Dialog::None),
                        "✕"
                    }
                }
                div { class: "modal-body", {children} }
            }
        }
    }
}

const OTHER: &str = "__other__";

/// A real drop-down list (works the same on phones and desktops), plus "Other…" for anything
/// not in the list, which then shows a text box.
#[component]
pub fn Choice(
    label: &'static str,
    #[props(default)] native: &'static str,
    options: &'static [&'static str],
    value: String,
    oninput: EventHandler<String>,
    #[props(default)] full: bool,
) -> Element {
    let known = options.contains(&value.as_str());
    let other = !value.is_empty() && !known;
    let sel = if other { OTHER.to_string() } else { value.clone() };
    let show_native = !native.is_empty() && native != label;
    rsx! {
        label { class: if full { "f full" } else { "f" },
            span {
                "{label}"
                if show_native {
                    em { " · {native}" }
                }
            }
            select {
                value: "{sel}",
                onchange: move |e| {
                    let v = e.value();
                    if v == OTHER { oninput.call("Other".to_string()); } else { oninput.call(v); }
                },
                option { value: "", selected: sel.is_empty(), "— select —" }
                for o in options.iter() {
                    option { value: "{o}", selected: *o == sel, "{o}" }
                }
                option { value: OTHER, selected: other, "Other…" }
            }
            if other {
                input {
                    r#type: "text",
                    dir: "auto",
                    value: "{value}",
                    placeholder: "Type here",
                    oninput: move |e| oninput.call(e.value()),
                }
            }
        }
    }
}

/// One bare drop-down of strings; the first entry ("—") means "not set".
#[component]
pub fn Pick(options: Vec<String>, value: String, placeholder: &'static str, onchange: EventHandler<String>) -> Element {
    rsx! {
        select {
            value: "{value}",
            onchange: move |e| onchange.call(e.value()),
            option { value: "", selected: value.is_empty(), "{placeholder}" }
            for o in options.iter() {
                option { value: "{o}", selected: *o == value, "{o}" }
            }
        }
    }
}

/// A label above a row of drop-downs (date, time, height…).
#[component]
pub fn Group(label: &'static str, #[props(default)] native: &'static str, #[props(default)] full: bool, children: Element) -> Element {
    let show_native = !native.is_empty() && native != label;
    rsx! {
        div { class: if full { "f full" } else { "f" },
            span {
                "{label}"
                if show_native {
                    em { " · {native}" }
                }
            }
            div { class: "picks", {children} }
        }
    }
}
