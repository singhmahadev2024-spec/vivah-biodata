//! Application state (the "view-model"). Views read these signals and call the
//! methods below; nothing here knows about the DOM.

use crate::platform;
use biodata_core::{Biodata, Date, Language};
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Edit,
    Preview,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dialog {
    None,
    Templates,
    Save,
    Library,
    /// Browse the 100 generated Ganesha designs (true = page-top emblem, false = background).
    ArtBrowser(bool),
}

#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct LibraryEntry {
    pub id: u64,
    pub name: String,
    pub saved: String,
    pub data: String,
}

#[derive(Clone, Copy)]
pub struct AppState {
    pub bio: Signal<Biodata>,
    pub today: Signal<Option<Date>>,
    pub loaded: Signal<bool>,
    pub tab: Signal<Tab>,
    pub dialog: Signal<Dialog>,
    pub status: Signal<String>,
    status_gen: Signal<u32>,
    pub phonetic: Signal<bool>,
    pub zoom: Signal<u32>,
    pub library: Signal<Vec<LibraryEntry>>,
    pub confirm_clear: Signal<bool>,
    /// Android-style navigation drawer (narrow screens).
    pub drawer: Signal<bool>,
    /// When on, picking a Ganesha design sets both the page-top image and the faint background.
    pub art_both: Signal<bool>,
    /// Usage-statistics choice: `None` = not asked yet.
    pub consent: Signal<Option<bool>>,
    history: Signal<Vec<Biodata>>,
    future: Signal<Vec<Biodata>>,
    base: Signal<Biodata>,
    edit_gen: Signal<u32>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            bio: use_signal(Biodata::default),
            today: use_signal(|| None),
            loaded: use_signal(|| false),
            tab: use_signal(|| Tab::Edit),
            dialog: use_signal(|| Dialog::None),
            status: use_signal(String::new),
            status_gen: use_signal(|| 0),
            phonetic: use_signal(|| false),
            zoom: use_signal(|| 0),
            library: use_signal(Vec::new),
            confirm_clear: use_signal(|| false),
            drawer: use_signal(|| false),
            art_both: use_signal(|| true),
            consent: use_signal(|| None),
            history: use_signal(Vec::new),
            future: use_signal(Vec::new),
            base: use_signal(Biodata::default),
            edit_gen: use_signal(|| 0),
        }
    }

    /// Record an anonymous usage event (no-op unless the build has a server and the user agreed).
    /// Opens the print dialog for the current biodata (shows the preview first so the page exists).
    pub fn print_now(mut self) {
        self.track("export", serde_json::json!({ "kind": "print" }));
        spawn(async move {
            self.tab.set(Tab::Preview);
            crate::platform::delay_ms(350).await;
            let html = biodata_core::render_html(&self.bio.read(), self.today.read().as_ref());
            let paper = self.bio.read().settings.paper.css();
            let name = self.bio.read().personal.full_name.trim().to_string();
            let job = if name.is_empty() { "Biodata".to_string() } else { format!("Biodata – {name}") };
            if !crate::platform::print(html, paper, job).await {
                self.say("Printing isn't available here – use Save & share → Web page (.html) and print it from a browser.");
            }
        });
    }

    /// Applies a Ganesha design to the page top or the faint background (or both when linked).
    pub fn pick_art(mut self, top: bool, art: biodata_core::Art) {
        let both = *self.art_both.peek();
        {
            let mut b = self.bio.write();
            if top || both { b.settings.emblem_art = art; }
            // The two bitmap paintings are not usable as a faint background, so they never go there.
            if (!top || both) && art.is_vector() { b.settings.watermark_art = art; }
        }
        self.track("art_changed", serde_json::json!({ "slot": if both { "both" } else if top { "emblem" } else { "background" }, "art": art.name() }));
    }

    pub fn track(self, name: &'static str, props: serde_json::Value) {
        if platform::analytics_url().is_none() || *self.consent.peek() != Some(true) {
            return;
        }
        let lang = self.bio.peek().settings.language.code();
        platform::track(name, &props.to_string(), lang);
    }

    /// Show a short message in the top bar, cleared after a few seconds.
    pub fn say(mut self, msg: impl Into<String>) {
        self.status.set(msg.into());
        let g = *self.status_gen.peek() + 1;
        self.status_gen.set(g);
        spawn(async move {
            platform::sleep_ms(3500).await;
            if *self.status_gen.peek() == g {
                self.status.set(String::new());
            }
        });
    }

    /// Called after every change of the biodata. Edits within 700 ms are merged into
    /// one undo step, so a burst of typing undoes in one go.
    pub fn record_edit(mut self) {
        let g = *self.edit_gen.peek() + 1;
        self.edit_gen.set(g);
        spawn(async move {
            platform::sleep_ms(700).await;
            if *self.edit_gen.peek() != g {
                return;
            }
            let cur = self.bio.peek().clone();
            let base = self.base.peek().clone();
            if cur != base {
                let mut h = self.history.write();
                h.push(base);
                if h.len() > 40 {
                    h.remove(0);
                }
                drop(h);
                self.future.write().clear();
                self.base.set(cur);
            }
        });
    }

    /// Treat the current biodata as the starting point (after loading a draft).
    pub fn reset_history(mut self) {
        self.base.set(self.bio.peek().clone());
        self.history.write().clear();
        self.future.write().clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.history.read().is_empty() || *self.bio.read() != *self.base.read()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.read().is_empty()
    }

    pub fn undo(mut self) {
        let cur = self.bio.peek().clone();
        let base = self.base.peek().clone();
        if cur != base {
            // unfinished burst: go back to where it started
            self.future.write().push(cur);
            self.bio.set(base);
        } else if let Some(prev) = self.history.write().pop() {
            self.future.write().push(cur);
            self.base.set(prev.clone());
            self.bio.set(prev);
        }
        let g = *self.edit_gen.peek() + 1;
        self.edit_gen.set(g);
    }

    pub fn redo(mut self) {
        if let Some(next) = self.future.write().pop() {
            let cur = self.bio.peek().clone();
            self.history.write().push(cur);
            self.base.set(next.clone());
            self.bio.set(next);
            let g = *self.edit_gen.peek() + 1;
            self.edit_gen.set(g);
        }
    }

    pub fn language(&self) -> Language {
        self.bio.read().settings.language
    }

    /// Script to type in when phonetic typing is on and supported.
    pub fn phonetic_script(&self) -> Option<biodata_core::Script> {
        let s = self.language().script();
        (*self.phonetic.read() && biodata_core::translit::supports(s)).then_some(s)
    }

    pub fn file_stem(&self) -> String {
        let b = self.bio.read();
        let slug: String = b
            .personal
            .full_name
            .trim()
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        let slug = slug.split('-').filter(|s| !s.is_empty()).collect::<Vec<_>>().join("-");
        if slug.is_empty() {
            "biodata".into()
        } else {
            format!("biodata-{slug}")
        }
    }

    pub fn persist_library(&self) {
        let json = serde_json::to_string(&*self.library.read()).unwrap_or_default();
        platform::save_library(json);
    }
}
