//! The data-entry forms.

use super::widgets::{Card, Choice, Group, Pick, Select, TextField};
use crate::platform;
use crate::state::{AppState, Dialog};
use biodata_core::labels::labels;
use biodata_core::suggestions as sg;
use biodata_core::translit;
use biodata_core::design::art_preview_uri;
use biodata_core::{format as fmt, completeness, Date, EduEntry, ExtraField, Sibling, Child, MAX_ROWS, SectionExtras, validate, Art, ColorTheme, FontSize, Gender, Invocation, Language, PaperSize, Severity};
use dioxus::prelude::*;

// Text field bound to a path on the `Biodata` signal: (state, English label, printed label, path…)
macro_rules! f {
    ($st:ident, $label:expr, $native:expr, $($path:tt)+) => {
        rsx! { TextField {
            label: $label,
            native: $native,
            value: $st.bio.read().$($path)+.clone(),
            oninput: move |v: String| { $st.bio.write().$($path)+ = v; },
        } }
    };
}
macro_rules! fl {
    ($st:ident, $label:expr, $native:expr, $list:expr, $($path:tt)+) => {
        rsx! { Choice {
            label: $label,
            native: $native,
            options: $list,
            value: $st.bio.read().$($path)+.clone(),
            oninput: move |v: String| { $st.bio.write().$($path)+ = v; },
        } }
    };
}
macro_rules! fm {
    ($st:ident, $label:expr, $native:expr, $($path:tt)+) => {
        rsx! { TextField {
            label: $label,
            native: $native,
            multiline: true,
            full: true,
            value: $st.bio.read().$($path)+.clone(),
            oninput: move |v: String| { $st.bio.write().$($path)+ = v; },
        } }
    };
}

#[component]
pub fn Editor() -> Element {
    let mut st = use_context::<AppState>();
    let l = labels(st.language());
    let t = crate::ui_text::ui(st.language());

    let issues = use_memo(move || match *st.today.read() {
        Some(t) => validate(&st.bio.read(), &t),
        None => Vec::new(),
    });
    let issue_list = issues.read().clone();
    let (done, total) = completeness(&st.bio.read());
    let pct = done * 100 / total;

    let s = st.bio.read().settings.clone();
    let lang_idx = Language::ALL.iter().position(|x| *x == s.language).unwrap_or(0);
    let inv_idx = Invocation::ALL.iter().position(|x| *x == s.invocation).unwrap_or(0);
    let fs_idx = FontSize::ALL.iter().position(|x| *x == s.font_size).unwrap_or(1);
    let paper_idx = PaperSize::ALL.iter().position(|x| *x == s.paper).unwrap_or(0);
    let gen_idx = Gender::ALL
        .iter()
        .position(|x| *x == st.bio.read().personal.gender)
        .unwrap_or(0);
    let photo = st.bio.read().personal.photo.clone();
    let has_photo = photo.is_some();
    let photo_src = photo.unwrap_or_default();
    let extras = st.bio.read().extra.clone();
    let can_type = translit::supports(s.language.script());
    let native_labels = s.language.has_native_labels();
    let photo_mode = if s.with_photo { "with photo" } else { "no photo" };

    rsx! {
        div { class: "meter", title: "{done} of {total} key fields filled",
            div { class: "bar", style: "width:{pct}%" }
            span { "{pct}% {t.complete}" }
        }

        Card { title: t.design, open: true,
            Select {
                label: t.language,
                value: lang_idx,
                options: Language::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                onchange: move |i: usize| {
                    st.bio.write().settings.language = Language::ALL[i];
                    st.track("language_changed", serde_json::json!({ "lang": Language::ALL[i].code() }));
                },
                full: true,
            }
            if !native_labels && s.language != Language::English {
                p { class: "hint full", "Printed field names for this language are shown in English for now; you can still type every value in its own script." }
            }
            if can_type {
                label { class: "check full",
                    input {
                        r#type: "checkbox",
                        checked: *st.phonetic.read(),
                        onchange: move |e| st.phonetic.set(e.checked()),
                    }
                    span { "Phonetic typing – type English letters, get {s.language.label()} (e.g. “namaste ”)" }
                }
            }
            button {
                class: "btn dark full",
                onclick: move |_| st.dialog.set(Dialog::Templates),
                "🎨 Template: {s.template.label()} · {photo_mode} — change…"
            }
            Select {
                label: "Invocation (top of page)",
                value: inv_idx,
                options: Invocation::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                onchange: move |i: usize| st.bio.write().settings.invocation = Invocation::ALL[i],
            }
            Select {
                label: "Text size",
                value: fs_idx,
                options: FontSize::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                onchange: move |i: usize| st.bio.write().settings.font_size = FontSize::ALL[i],
            }
            Select {
                label: t.paper,
                value: paper_idx,
                options: PaperSize::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                onchange: move |i: usize| st.bio.write().settings.paper = PaperSize::ALL[i],
            }
            if s.invocation == Invocation::Custom {
                {f!(st, "Custom invocation text", "", settings.custom_invocation)}
            }
            label { class: "check full",
                input {
                    r#type: "checkbox",
                    checked: s.artwork,
                    onchange: move |e| st.bio.write().settings.artwork = e.checked(),
                }
                span { "Deity artwork (hidden automatically for Ik Onkar and Bismillah)" }
            }
        }

        Card { title: "Colours & Ganesha artwork", open: true,
            super::consent::ConsentToggle {}
            div { class: "full",
                p { class: "sub", "Colour theme (applies to any template)" }
                div { class: "swatches",
                    for th in ColorTheme::ALL {
                        button {
                            key: "{th.label()}",
                            class: if s.theme == th { "sw on" } else { "sw" },
                            title: "{th.label()}",
                            aria_label: "{th.label()}",
                            style: "background:{th.swatch()}",
                            onclick: move |_| {
                                st.bio.write().settings.theme = th;
                                st.track("theme_changed", serde_json::json!({ "theme": th.label() }));
                            },
                            if th == ColorTheme::Original { "★" }
                        }
                    }
                }
                p { class: "hint", "{s.theme.label()}" }
            }
            div { class: "full",
                label { class: "consent-toggle",
                    input { r#type: "checkbox", checked: *st.art_both.read(), onchange: move |e| st.art_both.set(e.checked()) }
                    " Use the same Ganesha design for the page top and the faint background"
                }
                p { class: "sub", "Ganesha image at the top" }
                div { class: "artgrid",
                    for a in Art::ALL.into_iter().filter(|a| !a.is_decorated()) {
                        ArtButton { key: "e-{a.label()}", art: a, on: s.emblem_art == a, top: true }
                    }
                }
                p { class: "sub", "Decorated designs ({biodata_core::Decor::ALL.len() + 8} here, 200 more below)" }
                div { class: "artgrid",
                    for a in Art::ALL.into_iter().filter(|a| a.is_decorated()) {
                        ArtButton { key: "e-{a.label()}", art: a, on: s.emblem_art == a, top: true }
                    }
                }
                button { class: "btn wide", onclick: move |_| st.dialog.set(Dialog::ArtBrowser(true)),
                    if matches!(s.emblem_art, Art::Gen(_) | Art::Tint(_)) { "✓ " }
                    "Browse 200 more designs (100 coloured)…"
                }
                p { class: "sub", "Colour of the top Ganesha" }
                TintRow { top: true, current: s.emblem_tint }
            }
            div { class: "full",
                p { class: "sub", "Faint Ganesha behind the text" }
                div { class: "artgrid",
                    for a in Art::ALL.into_iter().filter(|a| a.is_vector() && !a.is_decorated()) {
                        ArtButton { key: "w-{a.label()}", art: a, on: s.watermark_art == a, top: false }
                    }
                }
                p { class: "sub", "Decorated designs ({biodata_core::Decor::ALL.len() + 8} here, 200 more below)" }
                div { class: "artgrid",
                    for a in Art::ALL.into_iter().filter(|a| a.is_decorated()) {
                        ArtButton { key: "w-{a.label()}", art: a, on: s.watermark_art == a, top: false }
                    }
                }
                button { class: "btn wide", onclick: move |_| st.dialog.set(Dialog::ArtBrowser(false)),
                    if matches!(s.watermark_art, Art::Gen(_) | Art::Tint(_)) { "✓ " }
                    "Browse 200 more backgrounds (100 coloured)…"
                }
                p { class: "sub", "Colour of the faint background Ganesha" }
                TintRow { top: false, current: s.watermark_tint }
            }
        }

        if !issue_list.is_empty() {
            details { class: "card", open: true,
                summary { "{t.checks} ({issue_list.len()})" }
                ul { class: "issues",
                    for (i, it) in issue_list.iter().enumerate() {
                        li { key: "{i}", class: if it.severity == Severity::Error { "error" } else { "" }, "{it.message}" }
                    }
                }
            }
        }

        Card { title: l.personal_details, open: true,
            div { class: "photo-row full",
                if has_photo {
                    img { class: "photo-thumb", src: "{photo_src}", alt: "Photograph" }
                } else {
                    div { class: "photo-empty", "No photo" }
                }
                div {
                    button {
                        class: "btn dark",
                        onclick: move |_| {
                            spawn(async move {
                                if let Some(p) = platform::pick_photo().await {
                                    st.bio.write().personal.photo = Some(p);
                                }
                            });
                        },
                        if has_photo { "{t.change_photo}" } else { "{t.add_photo}" }
                    }
                    if has_photo {
                        button {
                            class: "btn dark",
                            style: "margin-left:6px",
                            onclick: move |_| st.bio.write().personal.photo = None,
                            "{t.remove}"
                        }
                    }
                    p { class: "hint", "Photos stay on your device and are resized automatically." }
                }
            }
            div { class: "full", {f!(st, "Full name", l.name, personal.full_name)} }
            Select {
                label: "Gender",
                value: gen_idx,
                options: Gender::ALL.iter().map(|x| x.label()).collect::<Vec<_>>(),
                onchange: move |i: usize| st.bio.write().personal.gender = Gender::ALL[i],
            }
            DobPicker {}
            TimePicker {}
            {f!(st, "Place of birth", l.pob, personal.place_of_birth)}
            HeightPicker {}
            WeightPicker {}
            {fl!(st, "Complexion", l.complexion, sg::COMPLEXION, personal.complexion)}
            {fl!(st, "Body type", l.body_type, sg::BODY_TYPE, personal.body_type)}
            {fl!(st, "Blood group", l.blood_group, sg::BLOOD_GROUP, personal.blood_group)}
            {fl!(st, "Marital status", l.marital_status, sg::MARITAL_STATUS, personal.marital_status)}
            {fl!(st, "Religion", l.religion, sg::RELIGION, personal.religion)}
            {f!(st, "Caste", l.caste, personal.caste)}
            {f!(st, "Sub-caste", l.sub_caste, personal.sub_caste)}
            {f!(st, "Gotra", l.gotra, personal.gotra)}
            {f!(st, "Maternal gotra (Nanihal)", l.maternal_gotra, personal.maternal_gotra)}
            {fl!(st, "Mother tongue", l.mother_tongue, sg::MOTHER_TONGUE, personal.mother_tongue)}
            {fl!(st, "Diet", l.diet, sg::DIET, personal.diet)}
            {fl!(st, "Physical status", l.physical_status, sg::PHYSICAL_STATUS, personal.physical_status)}
            ExtraList { sec: 0 }
        }

        Card { title: l.about_me,
            {fm!(st, "A few lines about yourself", l.about_me, about.about_me)}
            ExtraList { sec: 1 }
        }

        Card { title: l.horoscope_details,
            {fl!(st, "Rashi", l.rashi, sg::RASHI, horoscope.rashi)}
            {fl!(st, "Nakshatra", l.nakshatra, sg::NAKSHATRA, horoscope.nakshatra)}
            {fl!(st, "Charan", l.charan, sg::CHARAN, horoscope.charan)}
            {fl!(st, "Manglik", l.manglik, sg::MANGLIK, horoscope.manglik)}
            {fl!(st, "Gan", l.gan, sg::GAN, horoscope.gan)}
            {fl!(st, "Nadi", l.nadi, sg::NADI, horoscope.nadi)}
            {f!(st, "Varna", l.varna, horoscope.varna)}
            {f!(st, "Kuldevta / Kuldevi", l.kuldevta, horoscope.kuldevta)}
            {f!(st, "Devak", l.devak, horoscope.devak)}
            ExtraList { sec: 2 }
        }

        Card { title: l.education_career,
            {f!(st, "Highest qualification", l.qualification, education.qualification)}
            {f!(st, "Education details", l.education_details, education.details)}
            {f!(st, "Occupation", l.occupation, education.occupation)}
            {f!(st, "Company / organisation", l.company, education.company)}
            {f!(st, "Designation", l.designation, education.designation)}
            {f!(st, "Annual income", l.income, education.income)}
            {f!(st, "Work location", l.work_location, education.work_location)}
            EduList {}
            ExtraList { sec: 3 }
        }

        Card { title: l.family_details,
            {f!(st, "Father's name", l.father_name, family.father_name)}
            {f!(st, "Father's occupation", l.father_occupation, family.father_occupation)}
            {f!(st, "Mother's name", l.mother_name, family.mother_name)}
            {f!(st, "Mother's occupation", l.mother_occupation, family.mother_occupation)}
            {f!(st, "Brother(s) – short note", l.brothers, family.brothers)}
            {f!(st, "Sister(s) – short note", l.sisters, family.sisters)}
            SiblingList { sisters: false }
            SiblingList { sisters: true }
            {fl!(st, "Family type", l.family_type, sg::FAMILY_TYPE, family.family_type)}
            {fl!(st, "Family values", l.family_values, sg::FAMILY_VALUES, family.family_values)}
            {fl!(st, "Family status", l.family_status, sg::FAMILY_STATUS, family.family_status)}
            {f!(st, "Native place", l.native_place, family.native_place)}
            div { class: "full", {f!(st, "Maternal uncle (Mama) & place", l.maternal_uncle, family.maternal_uncle)} }
            {fm!(st, "Relatives (Nate-sambandh)", l.relatives, family.relatives)}
            {fm!(st, "About family", l.about_family, family.about_family)}
            ChildList {}
            ExtraList { sec: 4 }
        }

        Card { title: l.expectations,
            {fm!(st, "What you are looking for", l.expectations, about.expectations)}
            ExtraList { sec: 5 }
        }

        Card { title: l.contact_details,
            {f!(st, "Contact person", l.contact_person, contact.contact_person)}
            {f!(st, "Relation with candidate", l.contact_relation, contact.relation)}
            {f!(st, "Mobile", l.mobile, contact.mobile)}
            {f!(st, "Alternate mobile", l.alt_mobile, contact.alt_mobile)}
            {f!(st, "WhatsApp", l.whatsapp, contact.whatsapp)}
            {f!(st, "Email", l.email, contact.email)}
            {fm!(st, "Address", l.address, contact.address)}
            ExtraList { sec: 6 }
        }

        Card { title: l.additional_details,
            for (i, x) in extras.iter().enumerate() {
                div { key: "{i}", class: "row full",
                    TextField {
                        label: "Label",
                        value: x.label.clone(),
                        oninput: move |v: String| {
                            if let Some(e) = st.bio.write().extra.get_mut(i) {
                                e.label = v;
                            }
                        },
                    }
                    TextField {
                        label: "Value",
                        value: x.value.clone(),
                        oninput: move |v: String| {
                            if let Some(e) = st.bio.write().extra.get_mut(i) {
                                e.value = v;
                            }
                        },
                    }
                    button {
                        class: "btn dark",
                        title: "Remove this row",
                        onclick: move |_| {
                            st.bio.write().extra.remove(i);
                        },
                        "✕"
                    }
                }
            }
            if extras.len() < MAX_ROWS {
                div { class: "full",
                    button {
                        class: "btn dark",
                        onclick: move |_| st.bio.write().extra.push(Default::default()),
                        "{t.add_row} ({extras.len()}/{MAX_ROWS})"
                    }
                }
            }
        }
    }
}

/// One tile of the Ganesha artwork pickers (top-of-page emblem or faint watermark).
#[component]
fn ArtButton(art: Art, on: bool, top: bool) -> Element {
    let st = use_context::<AppState>();
    rsx! {
        button {
            class: if on { "art on" } else { "art" },
            title: "{art.label()}",
            onclick: move |_| {
                st.pick_art(top, art);
            },
            if let Some(u) = art_preview_uri(art) {
                img { src: "{u}", alt: "" }
            } else {
                span { class: "none", if art == Art::None { "∅" } else { "★" } }
            }
            span { "{art.label()}" }
        }
    }
}

fn years() -> Vec<String> {
    (1950..=2010).rev().map(|y| y.to_string()).collect()
}

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

/// Date of birth as three drop-downs; stored as DD/MM/YYYY.
#[component]
fn DobPicker() -> Element {
    let mut st = use_context::<AppState>();
    let l = labels(st.language());
    let raw = st.bio.read().personal.dob.clone();
    let parsed = Date::parse(&raw);
    // keep a partly chosen date while the user is still picking
    let mut part = use_signal(|| (String::new(), String::new(), String::new()));
    let (d, m, y) = match parsed {
        Some(p) => (p.day.to_string(), MONTHS[(p.month - 1) as usize].to_string(), p.year.to_string()),
        None => part.read().clone(),
    };
    let mut commit = move |d: String, m: String, y: String| {
        part.set((d.clone(), m.clone(), y.clone()));
        let mi = MONTHS.iter().position(|x| *x == m).map(|i| i + 1);
        if let (Ok(dd), Some(mm), Ok(yy)) = (d.parse::<u32>(), mi, y.parse::<i32>()) {
            if let Some(dt) = Date::new(yy, mm as u32, dd) {
                st.bio.write().personal.dob = dt.to_display();
            } else {
                st.bio.write().personal.dob = String::new();
            }
        }
    };
    let odd = !raw.trim().is_empty() && parsed.is_none();
    rsx! {
        Group { label: "Date of birth", native: l.dob, full: true,
            Pick { options: (1..=31).map(|x| x.to_string()).collect(), value: d.clone(), placeholder: "Day",
                onchange: { let (m, y) = (m.clone(), y.clone()); move |v| commit(v, m.clone(), y.clone()) } }
            Pick { options: MONTHS.iter().map(|x| x.to_string()).collect(), value: m.clone(), placeholder: "Month",
                onchange: { let (d, y) = (d.clone(), y.clone()); move |v| commit(d.clone(), v, y.clone()) } }
            Pick { options: years(), value: y.clone(), placeholder: "Year",
                onchange: { let (d, m) = (d.clone(), m.clone()); move |v| commit(d.clone(), m.clone(), v) } }
        }
        if odd {
            p { class: "hint full", "“{raw}” is not a valid date – pick day, month and year above." }
        }
    }
}

/// Time of birth as hour / minute / AM-PM; stored as `07:12 AM`.
#[component]
fn TimePicker() -> Element {
    let mut st = use_context::<AppState>();
    let l = labels(st.language());
    let raw = st.bio.read().personal.time_of_birth.clone();
    let p = fmt::parse_time(&raw);
    let (h, m, ap) = match p {
        Some((h, m, pm)) => (h.to_string(), format!("{m:02}"), if pm { "PM" } else { "AM" }.to_string()),
        None => (String::new(), String::new(), String::new()),
    };
    let mut part = use_signal(|| (String::new(), String::new(), String::new()));
    let (h, m, ap) = if p.is_some() { (h, m, ap) } else { part.read().clone() };
    let mut commit = move |h: String, m: String, a: String| {
        part.set((h.clone(), m.clone(), a.clone()));
        if let (Ok(hh), Ok(mm)) = (h.parse::<u32>(), m.parse::<u32>()) {
            if !a.is_empty() {
                st.bio.write().personal.time_of_birth = fmt::format_time(hh, mm, a == "PM");
            }
        }
    };
    let odd = !raw.trim().is_empty() && p.is_none();
    rsx! {
        Group { label: "Time of birth", native: l.tob, full: true,
            Pick { options: (1..=12).map(|x| x.to_string()).collect(), value: h.clone(), placeholder: "Hour",
                onchange: { let (m, a) = (m.clone(), ap.clone()); move |v| commit(v, m.clone(), a.clone()) } }
            Pick { options: (0..60).map(|x| format!("{x:02}")).collect(), value: m.clone(), placeholder: "Min",
                onchange: { let (h, a) = (h.clone(), ap.clone()); move |v| commit(h.clone(), v, a.clone()) } }
            Pick { options: vec!["AM".into(), "PM".into()], value: ap.clone(), placeholder: "AM/PM",
                onchange: { let (h, m) = (h.clone(), m.clone()); move |v| commit(h.clone(), m.clone(), v) } }
        }
        if odd {
            p { class: "hint full", "“{raw}” – pick hour, minute and AM/PM to replace it." }
        }
    }
}

/// Height in feet and inches; stored as `5 ft 7 in (170 cm)`.
#[component]
fn HeightPicker() -> Element {
    let mut st = use_context::<AppState>();
    let l = labels(st.language());
    let raw = st.bio.read().personal.height.clone();
    let p = fmt::parse_height(&raw);
    let (ft, inch) = p.map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or_default();
    let mut part = use_signal(|| (String::new(), String::new()));
    let (ft, inch) = if p.is_some() { (ft, inch) } else { part.read().clone() };
    let mut commit = move |ft: String, inch: String| {
        part.set((ft.clone(), inch.clone()));
        if let Ok(f) = ft.parse::<u32>() {
            st.bio.write().personal.height = fmt::format_height(f, inch.parse().unwrap_or(0));
        }
    };
    let odd = !raw.trim().is_empty() && p.is_none();
    rsx! {
        Group { label: "Height", native: l.height,
            Pick { options: (3..=7).map(|x| format!("{x}")).collect(), value: ft.clone(), placeholder: "Feet",
                onchange: { let i = inch.clone(); move |v| commit(v, i.clone()) } }
            Pick { options: (0..12).map(|x| format!("{x}")).collect(), value: inch.clone(), placeholder: "Inches",
                onchange: { let f = ft.clone(); move |v| commit(f.clone(), v) } }
        }
        if odd {
            p { class: "hint full", "“{raw}” – pick feet and inches to replace it." }
        }
    }
}

/// Weight in kilograms; stored as `67 kg`.
#[component]
fn WeightPicker() -> Element {
    let mut st = use_context::<AppState>();
    let l = labels(st.language());
    let raw = st.bio.read().personal.weight.clone();
    let p = fmt::parse_weight(&raw);
    let odd = !raw.trim().is_empty() && p.is_none();
    rsx! {
        Group { label: "Weight", native: l.weight,
            Pick {
                options: (30..=150).map(|x| x.to_string()).collect(),
                value: p.map(|x| x.to_string()).unwrap_or_default(),
                placeholder: "kg",
                onchange: move |v: String| {
                    st.bio.write().personal.weight = v.parse().map(fmt::format_weight).unwrap_or_default();
                },
            }
        }
        if odd {
            p { class: "hint full", "“{raw}” – pick the weight in kg to replace it." }
        }
    }
}

/// Up to six extra, relabellable rows for one section.
#[component]
fn ExtraList(sec: usize) -> Element {
    let mut st = use_context::<AppState>();
    let rows = st.bio.read().section_extra.get(sec).clone();
    let name = SectionExtras::NAMES[sec];
    rsx! {
        for (i, x) in rows.iter().enumerate() {
            div { key: "{sec}-{i}", class: "row full",
                TextField {
                    label: "Field name",
                    placeholder: "e.g. Hobbies",
                    value: x.label.clone(),
                    oninput: move |v: String| {
                        if let Some(e) = st.bio.write().section_extra.get_mut(sec).get_mut(i) { e.label = v; }
                    },
                }
                TextField {
                    label: "Value",
                    value: x.value.clone(),
                    oninput: move |v: String| {
                        if let Some(e) = st.bio.write().section_extra.get_mut(sec).get_mut(i) { e.value = v; }
                    },
                }
                button {
                    class: "btn dark",
                    title: "Remove this field",
                    onclick: move |_| { st.bio.write().section_extra.get_mut(sec).remove(i); },
                    "✕"
                }
            }
        }
        if rows.len() < MAX_ROWS {
            div { class: "full",
                button {
                    class: "btn dark",
                    onclick: move |_| st.bio.write().section_extra.get_mut(sec).push(ExtraField::default()),
                    "+ Add a field to {name} ({rows.len()}/{MAX_ROWS})"
                }
            }
        }
    }
}

/// More qualifications beyond the first (course + details), up to six in all.
#[component]
fn EduList() -> Element {
    let mut st = use_context::<AppState>();
    let rows = st.bio.read().education.more.clone();
    rsx! {
        for (i, x) in rows.iter().enumerate() {
            div { key: "edu-{i}", class: "sub-card",
                h4 {
                    "Qualification {i + 2}"
                    button { class: "btn dark", onclick: move |_| { st.bio.write().education.more.remove(i); }, "✕" }
                }
                TextField { label: "Course / degree", placeholder: "e.g. MBA", value: x.course.clone(),
                    oninput: move |v: String| { if let Some(e) = st.bio.write().education.more.get_mut(i) { e.course = v; } } }
                TextField { label: "College, university & year", value: x.details.clone(),
                    oninput: move |v: String| { if let Some(e) = st.bio.write().education.more.get_mut(i) { e.details = v; } } }
            }
        }
        if rows.len() + 1 < MAX_ROWS {
            div { class: "full",
                button {
                    class: "btn dark",
                    onclick: move |_| st.bio.write().education.more.push(EduEntry::default()),
                    "+ Add another qualification ({rows.len() + 1}/{MAX_ROWS})"
                }
            }
        }
    }
}

/// Brothers (with wife) or sisters (with husband), each with occupations; up to six.
#[component]
fn SiblingList(sisters: bool) -> Element {
    let mut st = use_context::<AppState>();
    let rows = {
        let b = st.bio.read();
        if sisters { b.family.sister_list.clone() } else { b.family.brother_list.clone() }
    };
    let (who, spouse) = if sisters { ("Sister", "Husband") } else { ("Brother", "Wife") };
    let l_name: &'static str = if sisters { "Sister's name" } else { "Brother's name" };
    let l_occ: &'static str = if sisters { "Sister's occupation" } else { "Brother's occupation" };
    let l_sp: &'static str = if sisters { "Husband's name" } else { "Wife's name" };
    let l_spo: &'static str = if sisters { "Husband's occupation" } else { "Wife's occupation" };
    let add_label = format!("+ Add {} with {} ({}/{})", who.to_lowercase(), spouse.to_lowercase(), rows.len(), MAX_ROWS);
    macro_rules! list {
        ($b:expr) => { if sisters { &mut $b.family.sister_list } else { &mut $b.family.brother_list } };
    }
    rsx! {
        for (i, x) in rows.iter().enumerate() {
            div { key: "sib-{sisters}-{i}", class: "sub-card",
                h4 {
                    "{who} {i + 1}"
                    button { class: "btn dark", onclick: move |_| { let mut b = st.bio.write(); list!(b).remove(i); }, "✕" }
                }
                TextField { label: l_name, value: x.name.clone(),
                    oninput: move |v: String| { let mut b = st.bio.write(); if let Some(e) = list!(b).get_mut(i) { e.name = v; } } }
                TextField { label: l_occ, value: x.occupation.clone(),
                    oninput: move |v: String| { let mut b = st.bio.write(); if let Some(e) = list!(b).get_mut(i) { e.occupation = v; } } }
                TextField { label: l_sp, value: x.spouse.clone(),
                    oninput: move |v: String| { let mut b = st.bio.write(); if let Some(e) = list!(b).get_mut(i) { e.spouse = v; } } }
                TextField { label: l_spo, value: x.spouse_occupation.clone(),
                    oninput: move |v: String| { let mut b = st.bio.write(); if let Some(e) = list!(b).get_mut(i) { e.spouse_occupation = v; } } }
            }
        }
        if rows.len() < MAX_ROWS {
            div { class: "full",
                button {
                    class: "btn dark",
                    onclick: move |_| { let mut b = st.bio.write(); list!(b).push(Sibling::default()); },
                    "{add_label}"
                }
            }
        }
    }
}

/// The candidate's own children (for a second marriage), up to six.
#[component]
fn ChildList() -> Element {
    let mut st = use_context::<AppState>();
    let rows = st.bio.read().family.children.clone();
    rsx! {
        for (i, x) in rows.iter().enumerate() {
            div { key: "kid-{i}", class: "row full",
                TextField { label: "Child's name", value: x.name.clone(),
                    oninput: move |v: String| { if let Some(e) = st.bio.write().family.children.get_mut(i) { e.name = v; } } }
                TextField { label: "Age / living with", value: x.details.clone(),
                    oninput: move |v: String| { if let Some(e) = st.bio.write().family.children.get_mut(i) { e.details = v; } } }
                button { class: "btn dark", onclick: move |_| { st.bio.write().family.children.remove(i); }, "✕" }
            }
        }
        if rows.len() < MAX_ROWS {
            div { class: "full",
                button {
                    class: "btn dark",
                    onclick: move |_| st.bio.write().family.children.push(Child::default()),
                    "+ Add a child ({rows.len()}/{MAX_ROWS})"
                }
            }
        }
    }
}

/// Colour swatches for the Ganesha artwork ("Auto" follows the design and theme).
#[component]
fn TintRow(top: bool, current: Option<u8>) -> Element {
    let st = use_context::<AppState>();
    let n = biodata_core::ornaments::tint_count();
    rsx! {
        div { class: "tintrow",
            button {
                class: if current.is_none() { "auto on" } else { "auto" },
                title: "Automatic (follows the design and colour theme)",
                aria_label: "Automatic colour",
                onclick: move |_| st.set_tint(top, None),
            }
            for i in 0..n {
                {
                    let (name, hex) = biodata_core::ornaments::palette(i as u8);
                    rsx! {
                        button {
                            key: "{i}",
                            class: if current == Some(i as u8) { "on" } else { "" },
                            title: "{name}",
                            aria_label: "{name}",
                            style: "background:{hex}",
                            onclick: move |_| st.set_tint(top, Some(i as u8)),
                        }
                    }
                }
            }
        }
    }
}
