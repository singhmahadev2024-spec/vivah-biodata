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
