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
        }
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
