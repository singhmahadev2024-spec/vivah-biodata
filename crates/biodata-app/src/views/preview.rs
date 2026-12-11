use crate::platform;
use crate::state::AppState;
use biodata_core::render_html;
use dioxus::prelude::*;

#[component]
pub fn Preview() -> Element {
    let mut st = use_context::<AppState>();
    let html = use_memo(move || render_html(&st.bio.read(), st.today.read().as_ref()));

    // Re-fit whenever the page, the tab or the zoom changes.
    use_effect(move || {
        let _ = html();
        let _ = st.tab.read();
        platform::fit_preview(*st.zoom.read());
    });

    let z = *st.zoom.read();
    rsx! {
        div { class: "zoombar",
            button { class: if z == 0 { "on" } else { "" }, onclick: move |_| st.zoom.set(0), "Fit" }
            button { onclick: move |_| st.zoom.set(if z == 0 { 90 } else { z.saturating_sub(10).max(40) }), "−" }
            span { if z == 0 { "auto" } else { "{z}%" } }
            button { onclick: move |_| st.zoom.set(if z == 0 { 110 } else { (z + 10).min(200) }), "+" }
        }
        div { id: "sheetbox",
            iframe { id: "preview", title: "Biodata preview", srcdoc: html() }
        }
    }
}
