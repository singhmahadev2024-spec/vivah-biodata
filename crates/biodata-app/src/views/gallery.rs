//! Template gallery: "{t.with_photo}" / "{t.without_photo}" tabs, filtered by category.

use super::widgets::Modal;
use crate::state::{AppState, Dialog};
use crate::thumbs;
use biodata_core::{Category, TemplateKind};
use dioxus::prelude::*;

#[component]
pub fn Gallery() -> Element {
    let mut st = use_context::<AppState>();
    let t = crate::ui_text::ui(st.language());
    let mut cat = use_signal(|| None::<Category>);
    let with_photo = st.bio.read().settings.with_photo;
    let current = st.bio.read().settings.template;
    let uris = use_memo(move || {
        TemplateKind::ALL
            .iter()
            .map(|t| (thumbs::data_uri(*t, true), thumbs::data_uri(*t, false)))
            .collect::<Vec<_>>()
    });

    let list: Vec<(usize, TemplateKind)> = TemplateKind::ALL
        .iter()
        .copied()
        .enumerate()
        .filter(|(_, t)| cat().map(|c| t.category() == c).unwrap_or(true))
        .collect();

    rsx! {
        Modal { title: t.templates, wide: true,
            div { class: "seg",
                button {
                    class: if with_photo { "on" } else { "" },
                    onclick: move |_| st.bio.write().settings.with_photo = true,
                    "{t.with_photo}"
                }
                button {
                    class: if !with_photo { "on" } else { "" },
                    onclick: move |_| st.bio.write().settings.with_photo = false,
                    "{t.without_photo}"
                }
            }
            div { class: "chips",
                button { class: if cat().is_none() { "chip on" } else { "chip" }, onclick: move |_| cat.set(None), "{t.all}" }
                for c in Category::ALL {
                    button {
                        key: "{c.label()}",
                        class: if cat() == Some(c) { "chip on" } else { "chip" },
                        onclick: move |_| cat.set(Some(c)),
                        "{c.label()}"
                    }
                }
            }
            div { class: "tgrid",
                for (i, tk) in list {
                    button {
                        key: "{tk.id()}-{with_photo}",
                        class: if tk == current { "tcard on" } else { "tcard" },
                        onclick: move |_| {
                            st.bio.write().settings.template = tk;
                            st.track("template_selected", serde_json::json!({ "id": tk.id(), "photo": with_photo }));
                            st.dialog.set(Dialog::None);
                            st.say(format!("Template: {}", tk.label()));
                        },
                        img {
                            src: if with_photo { uris.read()[i].0.clone() } else { uris.read()[i].1.clone() },
                            alt: "{tk.label()}",
                            loading: "lazy",
                        }
                        span { class: "tname", "{tk.label()}" }
                        span { class: "tcat", "{tk.category().label()}" }
                    }
                }
            }
        }
    }
}
