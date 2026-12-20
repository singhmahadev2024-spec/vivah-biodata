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
    /// Check for / install a newer version.
    Updates,
    /// "Saved to …" confirmation with Open / Share buttons (Android).
    Saved,
    /// Share the PDF or the text on WhatsApp, Telegram, e-mail, SMS…
    Share,
    /// Browse the 100 generated Ganesha designs (true = page-top emblem, false = background).
    ArtBrowser(bool),
    /// Theme, app lock, reminder, backup & restore.
    Settings,
}

/// What to do with a freshly made PDF.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PdfNext {
    /// Just save it (and say where).
    Save,
    /// Save it and hand it to an app: `""` = the system share sheet, otherwise a package name.
    Share(&'static str),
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
    /// Latest published release (after a check) and what the update dialog should say.
    pub latest: Signal<Option<biodata_core::update::Release>>,
    pub upd_msg: Signal<String>,
    pub upd_busy: Signal<bool>,
    /// Android: "idle" | "downloading:NN" | "ready" | "failed".
    pub upd_dl: Signal<String>,
    pub auto_update: Signal<bool>,
    pub wifi_only: Signal<bool>,
    /// When on, picking a Ganesha design sets both the page-top image and the faint background.
    pub art_both: Signal<bool>,
    /// Usage-statistics choice: `None` = not asked yet.
    pub consent: Signal<Option<bool>>,
    /// The file the Android app saved last (shown in the "Saved" dialog).
    pub saved: Signal<Option<platform::Saved>>,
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
            latest: use_signal(|| None),
            upd_msg: use_signal(String::new),
            upd_busy: use_signal(|| false),
            upd_dl: use_signal(|| "idle".to_string()),
            auto_update: use_signal(|| false),
            wifi_only: use_signal(|| true),
            art_both: use_signal(|| true),
            consent: use_signal(|| None),
            saved: use_signal(|| None),
            history: use_signal(Vec::new),
            future: use_signal(Vec::new),
            base: use_signal(Biodata::default),
            edit_gen: use_signal(|| 0),
        }
    }

    /// Record an anonymous usage event (no-op unless the build has a server and the user agreed).
    /// Looks up the newest release. `silent` = automatic check (no "you're up to date" message).
    pub fn check_updates(mut self, silent: bool) {
        if *self.upd_busy.peek() {
            return;
        }
        self.upd_busy.set(true);
        spawn(async move {
            let target = platform::update_target();
            match platform::fetch_latest_release().await.and_then(|j| biodata_core::update::parse_release(&j, target)) {
                Some(r) => {
                    let newer = biodata_core::update::is_newer(&r.tag, platform::VERSION);
                    if newer {
                        self.upd_msg.set(format!("Version {} is available (you have {}).", r.tag.trim_start_matches(|c: char| !c.is_ascii_digit()), platform::VERSION));
                        if silent {
                            self.say("A new version is available – open Menu → Updates.");
                        }
                    } else if !silent {
                        self.upd_msg.set(format!("You're up to date (version {}).", platform::VERSION));
                    }
                    let auto_dl = newer && target == "android" && *self.auto_update.peek() && r.asset_url.is_some();
                    let url = r.asset_url.clone();
                    self.latest.set(Some(r));
                    if auto_dl && self.upd_dl.peek().as_str() == "idle" {
                        if let Some(u) = url {
                            self.start_download(u);
                        }
                    }
                }
                None => {
                    if !silent {
                        self.upd_msg.set("Couldn't reach the update server. Check your internet connection and try again.".into());
                    }
                }
            }
            self.upd_busy.set(false);
            platform::ls_set("vb_upd_last", &format!("{}", platform::now_ms().await));
        });
    }

    /// Android: download in the background (Android's download manager continues if the app is closed).
    pub fn start_download(mut self, url: String) {
        let wifi = *self.wifi_only.peek();
        spawn(async move {
            let r = platform::android_call("downloadUpdate", &serde_json::json!([url, wifi]).to_string()).await;
            if r.as_deref() == Some("ok") {
                self.upd_dl.set("downloading:0".into());
                self.upd_msg.set("Downloading the update in the background. You can keep using the app – Android will notify you when it's ready.".into());
                loop {
                    platform::sleep_ms(1500).await;
                    let st = platform::android_call("updateStatus", "[]").await.unwrap_or_default();
                    self.upd_dl.set(st.clone());
                    if !st.starts_with("downloading") {
                        break;
                    }
                }
            } else {
                self.upd_dl.set("failed".into());
                self.upd_msg.set(format!("Couldn't start the download ({}).", r.unwrap_or_else(|| "not supported here".into())));
            }
        });
    }

    /// Loads the saved update settings and syncs them to the Android service.
    pub async fn load_update_settings(mut self) {
        let auto = platform::ls_get("vb_auto_update").await.as_deref() == Some("1");
        let wifi = platform::ls_get("vb_wifi_only").await.as_deref() != Some("0");
        self.auto_update.set(auto);
        self.wifi_only.set(wifi);
        if platform::update_target() == "android" {
            let _ = platform::android_call("setAutoUpdate", &serde_json::json!([auto, wifi]).to_string()).await;
            if let Some(st) = platform::android_call("updateStatus", "[]").await {
                self.upd_dl.set(st);
            }
        }
        // Check at most twice a day.
        let last: i64 = platform::ls_get("vb_upd_last").await.and_then(|v| v.parse().ok()).unwrap_or(0);
        if !cfg!(feature = "web") && platform::now_ms().await - last > 12 * 3600 * 1000 {
            self.check_updates(true);
        }
    }

    pub fn save_update_settings(self) {
        let (auto, wifi) = (*self.auto_update.peek(), *self.wifi_only.peek());
        platform::ls_set("vb_auto_update", if auto { "1" } else { "0" });
        platform::ls_set("vb_wifi_only", if wifi { "1" } else { "0" });
        if platform::update_target() == "android" {
            spawn(async move {
                let _ = platform::android_call("setAutoUpdate", &serde_json::json!([auto, wifi]).to_string()).await;
            });
        }
    }

    /// Call after a file was saved: on Android shows the "Saved to …" dialog (with Open / Share),
    /// elsewhere just the status message.
    pub fn finish_save(mut self, msg: String) {
        match platform::take_saved() {
            Some(s) => {
                self.saved.set(Some(s));
                self.dialog.set(Dialog::Saved);
            }
            None => self.say(msg),
        }
    }

    /// Makes the PDF and then saves or shares it. On Android the app builds it itself (no print dialog,
    /// no need for the preview to be open); in browsers / on desktop it is drawn from the preview.
    pub fn make_pdf(mut self, next: PdfNext) {
        self.say("Preparing the PDF…");
        spawn(async move {
            let (html, paper, name_for_title) = {
                let b = self.bio.read();
                (biodata_core::render_html(&b, self.today.read().as_ref()), b.settings.paper.css().to_lowercase(), b.personal.full_name.trim().to_string())
            };
            let title = if name_for_title.is_empty() { "Biodata".to_string() } else { format!("Biodata – {name_for_title}") };
            let file = format!("{}.pdf", self.file_stem());
            match platform::make_pdf_native(html, &paper, file.clone()).await {
                platform::NativePdf::Saved(s) => match next {
                    PdfNext::Save => {
                        platform::set_saved(s);
                        self.finish_save("PDF saved.".into());
                    }
                    PdfNext::Share(pkg) => {
                        self.dialog.set(Dialog::None);
                        if platform::share_file(&s.uri, "application/pdf", &title, &title, pkg).await {
                            self.say(format!("PDF saved to {} – choose where to send it.", s.place));
                        } else {
                            self.say(format!("PDF saved to {} – sharing isn't available on this phone.", s.place));
                        }
                    }
                },
                platform::NativePdf::Failed(why) => {
                    self.track("export_failed", serde_json::json!({ "kind": "pdf", "why": why }));
                    self.say("Couldn't build the PDF directly – opening the print dialog (choose Save as PDF).");
                    self.dialog.set(Dialog::None);
                    self.print_now();
                }
                platform::NativePdf::Unavailable => {
                    self.tab.set(Tab::Preview);
                    platform::delay_ms(350).await;
                    match platform::export_pdf(&paper).await {
                        Some(url) => {
                            if let PdfNext::Share(_) = next {
                                if platform::share_pdf_web(&file, url.clone(), &title).await {
                                    self.dialog.set(Dialog::None);
                                    return;
                                }
                            }
                            let m = platform::download_data_url(&file, "application/pdf", url).await;
                            self.dialog.set(Dialog::None);
                            self.say(if next == PdfNext::Save { m } else { format!("{m} – sharing files isn't supported here, attach the saved PDF in your chat app.") });
                        }
                        None => {
                            self.track("export_failed", serde_json::json!({ "kind": "pdf" }));
                            self.say("Couldn't create the PDF here – try “Print…” and choose Save as PDF.");
                        }
                    }
                }
            }
        });
    }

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

    /// Set the colour of the top Ganesha or the faint background one (both when "same design" is ticked).
    pub fn set_tint(mut self, top: bool, tint: Option<u8>) {
        let both = *self.art_both.peek();
        {
            let mut b = self.bio.write();
            if top || both { b.settings.emblem_tint = tint; }
            if !top || both { b.settings.watermark_tint = tint; }
        }
        self.track("art_colour_changed", serde_json::json!({ "slot": if top { "emblem" } else { "background" } }));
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
