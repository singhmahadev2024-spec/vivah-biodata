//! Renders a [`Biodata`] into a self-contained, A4, print-ready HTML document.
//!
//! The same HTML is used for the live preview, the downloadable `.html` file
//! and "Print / Save as PDF", so what you see is exactly what you get.
//! Ornaments (borders, dividers, corner diamonds) are pure CSS so they do not
//! depend on any font having decorative glyphs.

use crate::date::Date;
use crate::labels::{labels, Labels};
use crate::model::{Biodata, Gender, Language, TemplateKind};

/// Escape text for safe inclusion in HTML text and attribute values.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// Returns the photo data URL only if it is a base64 raster image data URL.
/// This keeps `javascript:` URLs and attribute-breaking input out of `<img src>`.
pub fn safe_photo(photo: &str) -> Option<&str> {
    const PREFIXES: [&str; 4] = [
        "data:image/jpeg;base64,",
        "data:image/png;base64,",
        "data:image/webp;base64,",
        "data:image/gif;base64,",
    ];
    let prefix = PREFIXES.iter().find(|p| photo.starts_with(**p))?;
    let body = &photo[prefix.len()..];
    let ok = !body.is_empty()
        && body
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || c == b'+' || c == b'/' || c == b'=');
    ok.then_some(photo)
}

struct Theme {
    paper: &'static str,
    desk: &'static str,
    primary: &'static str,
    on_primary: &'static str,
    accent: &'static str,
    text: &'static str,
    h3_bg: &'static str,
    h3_color: &'static str,
    h3_border: &'static str,
    serif: bool,
}

fn theme(t: TemplateKind) -> Theme {
    match t {
        TemplateKind::RoyalMaroon => Theme {
            paper: "#fffaf0",
            desk: "#e8e2d6",
            primary: "#7b1e2b",
            on_primary: "#fff1cf",
            accent: "#c9a227",
            text: "#2b1c1c",
            h3_bg: "#7b1e2b",
            h3_color: "#fff1cf",
            h3_border: "0",
            serif: true,
        },
        TemplateKind::SaffronMarigold => Theme {
            paper: "#fff8ec",
            desk: "#efe6d6",
            primary: "#c2410c",
            on_primary: "#ffffff",
            accent: "#f59e0b",
            text: "#3a2512",
            h3_bg: "#c2410c",
            h3_color: "#ffffff",
            h3_border: "0",
            serif: false,
        },
        TemplateKind::EmeraldTemple => Theme {
            paper: "#fbfaf2",
            desk: "#e4e8df",
            primary: "#0f5132",
            on_primary: "#f6e7b4",
            accent: "#b8860b",
            text: "#1f2a24",
            h3_bg: "#0f5132",
            h3_color: "#f6e7b4",
            h3_border: "0",
            serif: true,
        },
        TemplateKind::ClassicMinimal => Theme {
            paper: "#ffffff",
            desk: "#ececec",
            primary: "#222222",
            on_primary: "#222222",
            accent: "#8a8a8a",
            text: "#1a1a1a",
            h3_bg: "transparent",
            h3_color: "#222222",
            h3_border: "0.4mm solid #222222",
            serif: true,
        },
    }
}

const SCRIPT_FALLBACKS: &str = "\"Noto Sans Gurmukhi\",\"Gurmukhi MN\",\"Raavi\",\"Noto Naskh Arabic\",\"Amiri\",\"Traditional Arabic\"";

const BASE_CSS: &str = r#"
*{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--desk)}
body{font-family:var(--font);color:var(--text);-webkit-print-color-adjust:exact;print-color-adjust:exact;line-height:1.35}
.sheet{width:210mm;min-height:297mm;margin:0 auto;padding:7mm;background:var(--paper)}
.frame{position:relative;min-height:283mm;padding:9mm 10mm;border:1.2mm double var(--primary);box-shadow:inset 0 0 0 2.2mm var(--paper),inset 0 0 0 2.6mm var(--accent)}
.corner{position:absolute;width:4.2mm;height:4.2mm;background:var(--accent);transform:rotate(45deg)}
.c1{top:-2.7mm;left:-2.7mm}.c2{top:-2.7mm;right:-2.7mm}.c3{bottom:-2.7mm;left:-2.7mm}.c4{bottom:-2.7mm;right:-2.7mm}
.inv{text-align:center;font-size:20pt;font-weight:700;color:var(--primary);margin:0 0 1.5mm;line-height:1.5}
h1.title{text-align:center;font-size:17pt;margin:0;color:var(--primary);font-weight:700}
.en h1.title{letter-spacing:.35em}
.divider{display:flex;align-items:center;gap:3mm;margin:2.5mm 0 3.5mm}
.divider::before,.divider::after{content:"";flex:1;height:.4mm;background:linear-gradient(90deg,transparent,var(--accent),transparent)}
.divider i{display:block;width:2.6mm;height:2.6mm;background:var(--accent);transform:rotate(45deg)}
.name{text-align:center;font-size:19pt;font-weight:700;margin:0 0 4mm}
.top{display:flex;gap:6mm;align-items:flex-start}
.top .main{flex:1;min-width:0}
.photo{width:42mm;flex:none;margin-top:1mm}
.photo img{display:block;width:100%;aspect-ratio:3/4;object-fit:cover;background:#fff;padding:.8mm;border:.8mm solid var(--accent)}
.sec{margin-bottom:4mm}
.sec h3{break-after:avoid;margin:0 0 .5mm;padding:1.3mm 3mm;font-size:11pt;font-weight:700;background:var(--h3-bg);color:var(--h3-color);border-bottom:var(--h3-border)}
.kv tr{break-inside:avoid}
.kv{width:100%;border-collapse:collapse;font-size:10.5pt}
.kv th{width:36%;text-align:left;font-weight:600;color:var(--primary);vertical-align:top;padding:1.1mm 2mm;border-bottom:.2mm dotted var(--accent)}
.kv th::after{content:" :"}
.kv td{vertical-align:top;padding:1.1mm 2mm;border-bottom:.2mm dotted var(--accent);white-space:pre-line;overflow-wrap:anywhere}
.para{padding:1.6mm 3mm;font-size:10.5pt;line-height:1.5;white-space:pre-line;overflow-wrap:anywhere}
.cols{display:flex;gap:5mm}.cols>.sec{flex:1;min-width:0}
.pager{width:100%;border-collapse:collapse}
.pager>thead,.pager>tfoot{display:none}
.pager>tbody>tr>td{padding:0}
@media print{
@page{size:A4;margin:0}
.sheet{width:auto;min-height:0;margin:0;padding:0;background:none}
.frame{border:0;box-shadow:none;padding:0;min-height:0}
.frame>.corner{display:none}
.pager>thead{display:table-header-group}
.pager>tfoot{display:table-footer-group}
.pager .sp{height:17mm;padding:0}
.pager>tbody>tr>td{padding:0 19mm}
}
"#;

/// Page frame for print: an SVG tile exactly one A4 page tall, repeated down the
/// root background so every printed page gets the same border and corner ornaments.
fn print_frame_css(th: &Theme) -> String {
    let enc = |c: &str| c.replace('#', "%23");
    let (pr, ac) = (enc(th.primary), enc(th.accent));
    let svg = format!(
        "%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 210 297'%3E\
         %3Crect x='6' y='6' width='198' height='285' fill='none' stroke='{pr}' stroke-width='.45'/%3E\
         %3Crect x='7.4' y='7.4' width='195.2' height='282.2' fill='none' stroke='{pr}' stroke-width='.45'/%3E\
         %3Crect x='9.6' y='9.6' width='190.8' height='277.8' fill='none' stroke='{ac}' stroke-width='.3'/%3E\
         %3Cg fill='{ac}'%3E\
         %3Crect x='-2' y='-2' width='4' height='4' transform='translate(6 6) rotate(45)'/%3E\
         %3Crect x='-2' y='-2' width='4' height='4' transform='translate(204 6) rotate(45)'/%3E\
         %3Crect x='-2' y='-2' width='4' height='4' transform='translate(6 291) rotate(45)'/%3E\
         %3Crect x='-2' y='-2' width='4' height='4' transform='translate(204 291) rotate(45)'/%3E\
         %3C/g%3E%3C/svg%3E"
    );
    format!(
        "@media print{{html{{background:{} url(\"data:image/svg+xml,{}\") 0 0/210mm 297mm repeat-y}}body{{background:transparent}}}}",
        th.paper, svg
    )
}

#[derive(Default)]
struct Rows(Vec<(String, String)>);

impl Rows {
    fn add(&mut self, label: &str, value: &str) {
        let v = value.trim();
        if !v.is_empty() {
            self.0.push((label.to_string(), v.to_string()));
        }
    }
}

fn kv_section(out: &mut String, title: &str, rows: &Rows) {
    if rows.0.is_empty() {
        return;
    }
    out.push_str("<div class=\"sec\"><h3>");
    out.push_str(&escape_html(title));
    out.push_str("</h3><table class=\"kv\">");
    for (k, v) in &rows.0 {
        out.push_str("<tr><th>");
        out.push_str(&escape_html(k));
        out.push_str("</th><td>");
        out.push_str(&escape_html(v));
        out.push_str("</td></tr>");
    }
    out.push_str("</table></div>");
}

fn para_section(out: &mut String, title: &str, text: &str) {
    let t = text.trim();
    if t.is_empty() {
        return;
    }
    out.push_str("<div class=\"sec\"><h3>");
    out.push_str(&escape_html(title));
    out.push_str("</h3><div class=\"para\">");
    out.push_str(&escape_html(t));
    out.push_str("</div></div>");
}

fn gender_label(g: Gender, l: &Labels) -> &'static str {
    match g {
        Gender::Male => l.male,
        Gender::Female => l.female,
        Gender::Other => l.other,
        Gender::Unspecified => "",
    }
}

fn dob_text(dob: &str, today: Option<&Date>, l: &Labels) -> String {
    match Date::parse(dob) {
        Some(d) => match today.and_then(|t| d.age_on(t)) {
            Some(age) => format!("{} ({} {})", d.to_display(), age, l.years),
            None => d.to_display(),
        },
        None => dob.trim().to_string(),
    }
}

/// Render a complete HTML document. Pass `today` to show the age next to the
/// date of birth; pass `None` to omit it.
pub fn render_html(b: &Biodata, today: Option<&Date>) -> String {
    let lang = b.settings.language;
    let l = labels(lang);
    let th = theme(b.settings.template);
    let p = &b.personal;

    let body_font = if th.serif {
        "\"Noto Serif Devanagari\",\"Noto Sans Devanagari\",\"Mangal\",\"Nirmala UI\",\"Kohinoor Devanagari\",Georgia,\"Times New Roman\",serif"
    } else {
        "\"Noto Sans Devanagari\",\"Nirmala UI\",\"Mangal\",\"Kohinoor Devanagari\",\"Segoe UI\",Roboto,Arial,sans-serif"
    };

    let mut html = String::with_capacity(16 * 1024);
    html.push_str("<!DOCTYPE html>\n<html lang=\"");
    html.push_str(lang.code());
    html.push_str("\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>");
    let name = p.full_name.trim();
    html.push_str(&escape_html(&if name.is_empty() {
        l.title.to_string()
    } else {
        format!("{} – {}", l.title, name)
    }));
    html.push_str("</title><style>:root{");
    for (k, v) in [
        ("paper", th.paper),
        ("desk", th.desk),
        ("primary", th.primary),
        ("on-primary", th.on_primary),
        ("accent", th.accent),
        ("text", th.text),
        ("h3-bg", th.h3_bg),
        ("h3-color", th.h3_color),
        ("h3-border", th.h3_border),
    ] {
        html.push_str(&format!("--{k}:{v};"));
    }
    html.push_str(&format!("--font:{body_font},{SCRIPT_FALLBACKS};}}"));
    html.push_str(BASE_CSS);
    html.push_str(&print_frame_css(&th));
    html.push_str("</style></head><body class=\"");
    html.push_str(match lang {
        Language::English => "en",
        Language::Hindi => "hi",
    });
    html.push_str("\"><div class=\"sheet\"><div class=\"frame\">");
    html.push_str("<span class=\"corner c1\"></span><span class=\"corner c2\"></span><span class=\"corner c3\"></span><span class=\"corner c4\"></span>");
    html.push_str("<table class=\"pager\"><thead><tr><td class=\"sp\"></td></tr></thead><tfoot><tr><td class=\"sp\"></td></tr></tfoot><tbody><tr><td>");

    if let Some(text) = b.settings.invocation.text(&b.settings.custom_invocation) {
        html.push_str("<div class=\"inv\"");
        if b.settings.invocation.is_rtl() {
            html.push_str(" dir=\"rtl\"");
        }
        html.push('>');
        html.push_str(&escape_html(&text));
        html.push_str("</div>");
    }
    html.push_str("<h1 class=\"title\">");
    html.push_str(&escape_html(l.title));
    html.push_str("</h1><div class=\"divider\"><i></i></div>");

    if !name.is_empty() {
        html.push_str("<div class=\"name\">");
        html.push_str(&escape_html(name));
        html.push_str("</div>");
    }

    // Personal details beside the photograph.
    let mut personal = Rows::default();
    personal.add(l.gender, gender_label(p.gender, l));
    personal.add(l.dob, &dob_text(&p.dob, today, l));
    personal.add(l.tob, &p.time_of_birth);
    personal.add(l.pob, &p.place_of_birth);
    personal.add(l.height, &p.height);
    personal.add(l.weight, &p.weight);
    personal.add(l.complexion, &p.complexion);
    personal.add(l.body_type, &p.body_type);
    personal.add(l.blood_group, &p.blood_group);
    personal.add(l.marital_status, &p.marital_status);
    personal.add(l.religion, &p.religion);
    personal.add(l.caste, &p.caste);
    personal.add(l.sub_caste, &p.sub_caste);
    personal.add(l.gotra, &p.gotra);
    personal.add(l.mother_tongue, &p.mother_tongue);
    personal.add(l.diet, &p.diet);
    personal.add(l.physical_status, &p.physical_status);

    html.push_str("<div class=\"top\"><div class=\"main\">");
    kv_section(&mut html, l.personal_details, &personal);
    html.push_str("</div>");
    if let Some(src) = p.photo.as_deref().and_then(safe_photo) {
        html.push_str("<div class=\"photo\"><img alt=\"");
        html.push_str(&escape_html(l.photo_alt));
        html.push_str("\" src=\"");
        html.push_str(src);
        html.push_str("\"></div>");
    }
    html.push_str("</div>");

    para_section(&mut html, l.about_me, &b.about.about_me);

    let h = &b.horoscope;
    let mut horo = Rows::default();
    horo.add(l.rashi, &h.rashi);
    horo.add(l.nakshatra, &h.nakshatra);
    horo.add(l.charan, &h.charan);
    horo.add(l.manglik, &h.manglik);
    horo.add(l.gan, &h.gan);
    horo.add(l.nadi, &h.nadi);
    kv_section(&mut html, l.horoscope_details, &horo);

    let e = &b.education;
    let mut edu = Rows::default();
    edu.add(l.qualification, &e.qualification);
    edu.add(l.education_details, &e.details);
    edu.add(l.occupation, &e.occupation);
    edu.add(l.company, &e.company);
    edu.add(l.designation, &e.designation);
    edu.add(l.income, &e.income);
    edu.add(l.work_location, &e.work_location);
    kv_section(&mut html, l.education_career, &edu);

    let f = &b.family;
    let mut fam = Rows::default();
    fam.add(l.father_name, &f.father_name);
    fam.add(l.father_occupation, &f.father_occupation);
    fam.add(l.mother_name, &f.mother_name);
    fam.add(l.mother_occupation, &f.mother_occupation);
    fam.add(l.brothers, &f.brothers);
    fam.add(l.sisters, &f.sisters);
    fam.add(l.family_type, &f.family_type);
    fam.add(l.family_values, &f.family_values);
    fam.add(l.family_status, &f.family_status);
    fam.add(l.native_place, &f.native_place);
    fam.add(l.maternal_uncle, &f.maternal_uncle);
    fam.add(l.about_family, &f.about_family);
    kv_section(&mut html, l.family_details, &fam);

    para_section(&mut html, l.expectations, &b.about.expectations);

    let mut extra = Rows::default();
    for x in &b.extra {
        extra.add(&x.label, &x.value);
    }
    kv_section(&mut html, l.additional_details, &extra);

    let c = &b.contact;
    let mut contact = Rows::default();
    contact.add(l.contact_person, &c.contact_person);
    contact.add(l.mobile, &c.mobile);
    contact.add(l.alt_mobile, &c.alt_mobile);
    contact.add(l.email, &c.email);
    contact.add(l.address, &c.address);
    kv_section(&mut html, l.contact_details, &contact);

    html.push_str("</td></tr></tbody></table></div></div></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Invocation;
    use crate::sample::sample;

    fn today() -> Date {
        Date::new(2026, 12, 9).unwrap()
    }

    #[test]
    fn escapes_html_everywhere() {
        let mut b = Biodata::default();
        b.personal.full_name = "<script>alert(1)</script>".into();
        b.extra.push(crate::model::ExtraField {
            label: "<b>x</b>".into(),
            value: "\"q\" & 'a'".into(),
        });
        let h = render_html(&b, None);
        assert!(!h.contains("<script>alert"));
        assert!(h.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(h.contains("&lt;b&gt;x&lt;/b&gt;"));
        assert!(h.contains("&quot;q&quot; &amp; &#39;a&#39;"));
    }

    #[test]
    fn empty_fields_and_sections_are_omitted() {
        let mut b = Biodata::default();
        b.personal.full_name = "Test".into();
        b.personal.caste = "  ".into();
        let h = render_html(&b, None);
        assert!(!h.contains("Caste"));
        assert!(!h.contains("Horoscope Details"));
        assert!(!h.contains("Contact Details"));
    }

    #[test]
    fn age_is_shown_next_to_dob() {
        let b = sample();
        let h = render_html(&b, Some(&today()));
        assert!(h.contains("14/08/1998 (28 yrs)"), "{h}");
        let h2 = render_html(&b, None);
        assert!(h2.contains("14/08/1998") && !h2.contains("yrs)"));
    }

    #[test]
    fn every_template_and_language_renders() {
        for t in TemplateKind::ALL {
            for lang in Language::ALL {
                let mut b = sample();
                b.settings.template = t;
                b.settings.language = lang;
                let h = render_html(&b, Some(&today()));
                assert!(h.starts_with("<!DOCTYPE html>"));
                assert!(h.ends_with("</html>"));
                assert!(h.contains(&format!("lang=\"{}\"", lang.code())));
                assert!(h.contains(theme(t).primary));
                assert!(h.contains("Ananya Verma"));
            }
        }
    }

    #[test]
    fn hindi_uses_devanagari_labels_and_ganesh_invocation() {
        let mut b = sample();
        b.settings.language = Language::Hindi;
        let h = render_html(&b, Some(&today()));
        assert!(h.contains("बायोडाटा"));
        assert!(h.contains("पिता का नाम"));
        assert!(h.contains("॥ श्री गणेशाय नमः ॥"));
        assert!(h.contains("(28 वर्ष)"));
    }

    #[test]
    fn invocation_variants() {
        let mut b = sample();
        b.settings.invocation = Invocation::None;
        assert!(!render_html(&b, None).contains("class=\"inv\""));
        b.settings.invocation = Invocation::Custom;
        b.settings.custom_invocation = "Jai <Mata> Di".into();
        let h = render_html(&b, None);
        assert!(h.contains("Jai &lt;Mata&gt; Di"));
        b.settings.custom_invocation = "  ".into();
        assert!(!render_html(&b, None).contains("class=\"inv\""));
        b.settings.invocation = Invocation::Bismillah;
        assert!(render_html(&b, None).contains("dir=\"rtl\""));
    }

    #[test]
    fn photo_must_be_a_base64_image_data_url() {
        assert!(safe_photo("data:image/jpeg;base64,/9j/4AAQSkZJRg==").is_some());
        assert!(safe_photo("javascript:alert(1)").is_none());
        assert!(safe_photo("https://example.com/a.jpg").is_none());
        assert!(safe_photo("data:image/png;base64,AAAA\" onerror=\"alert(1)").is_none());
        assert!(safe_photo("data:image/svg+xml;base64,PHN2Zz4=").is_none());
        assert!(safe_photo("data:image/png;base64,").is_none());

        let mut b = sample();
        b.personal.photo = Some("data:image/png;base64,iVBORw0KGgo=".into());
        assert!(render_html(&b, None).contains("<img"));
        b.personal.photo = Some("javascript:alert(1)".into());
        assert!(!render_html(&b, None).contains("<img"));
    }

    #[test]
    fn json_round_trip_and_forward_compatibility() {
        let b = sample();
        let back = Biodata::from_json(&b.to_json()).unwrap();
        assert_eq!(b, back);
        // Older/partial files still load; unknown fields are ignored.
        let partial =
            Biodata::from_json(r#"{"personal":{"full_name":"A"},"future_field":1}"#).unwrap();
        assert_eq!(partial.personal.full_name, "A");
        assert!(Biodata::from_json("not json").is_err());
    }
}
