//! Renders a [`Biodata`] into a self-contained, A4, print-ready HTML document.
//!
//! The same HTML is used for the live preview, the downloadable `.html` file
//! and "Print / Save as PDF", so what you see is exactly what you get.
//! Ornaments (borders, dividers, corner diamonds) are pure CSS so they do not
//! depend on any font having decorative glyphs.

use crate::date::Date;
use crate::assets;
use crate::design::{page_tile, resolve, Design};
use crate::labels::{labels, Labels};
use crate::model::{Biodata, ExtraField, Gender, Invocation, Script, Sibling, MAX_ROWS};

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

const SCREEN_CSS: &str = r#"
*{box-sizing:border-box}
html,body{margin:0;padding:0;background:var(--desk)}
body{font-family:var(--font);color:var(--text);font-size:calc(10.5pt*var(--fs));-webkit-print-color-adjust:exact;print-color-adjust:exact;line-height:1.4}
.sheet{width:var(--pw);min-height:var(--ph);margin:0 auto;padding:15mm 20mm;background-color:var(--paper);background-image:var(--tile);background-size:var(--pw) var(--ph);background-repeat:repeat-y}
.inv{text-align:center;font-size:1.7em;font-weight:700;color:var(--title);margin:0 0 1mm;line-height:1.5}
.emblem{display:block;margin:0 auto 1mm;height:var(--emb-h);width:auto}
h1.title{text-align:center;font-size:1.55em;margin:0;color:var(--title);font-weight:700}
.latin h1.title{letter-spacing:.35em}
.divider{display:flex;align-items:center;gap:3mm;margin:2mm 0 3mm}
.divider::before,.divider::after{content:"";flex:1;height:.4mm;background:linear-gradient(90deg,transparent,var(--accent),transparent)}
.divider i{display:block;width:2.4mm;height:2.4mm;background:var(--accent);transform:rotate(45deg)}
.name{text-align:center;font-size:1.8em;font-weight:700;margin:0 0 3.5mm;color:var(--title)}
.top{display:flex;gap:6mm;align-items:flex-start}
.top .main{flex:1;min-width:0}
.photo{width:40mm;flex:none;margin-top:1mm}
.photo .box{aspect-ratio:3/4;padding:.8mm;border:.8mm solid var(--accent);background:#fff}
.photo img{display:block;width:100%;height:100%;object-fit:cover}
.photo .ph{display:flex;align-items:center;justify-content:center;height:100%;border:.2mm dashed #b5b5b5;color:#9a9a9a;font-size:.8em;text-align:center}
.sec{margin-bottom:3.6mm}
.sec h3{break-after:avoid;margin:0 0 .8mm;font-size:1.05em;font-weight:700}
.hd-bar h3{padding:1.3mm 3mm;background:var(--h-bg);color:var(--h-fg)}
.hd-line h3{padding:0 0 .9mm;color:var(--h-fg);border-bottom:.5mm solid var(--accent)}
.hd-caps h3{padding:0 0 1mm;color:var(--h-fg);border-bottom:.25mm solid var(--accent);font-size:.98em}
.latin.hd-caps h3{text-transform:uppercase;letter-spacing:.14em}
.hd-left h3{padding:.3mm 0 .3mm 2.6mm;color:var(--h-fg);border-left:1.6mm solid var(--accent)}
.hd-centre h3{text-align:center;padding:0 0 .9mm;color:var(--h-fg);border-bottom:.4mm solid var(--accent)}
.kv{width:100%;border-collapse:collapse}
.kv tr{break-inside:avoid}
.kv th{position:relative;width:36%;text-align:left;font-weight:600;color:var(--label);vertical-align:top;padding:.75mm 4mm .75mm 0}
.kv th::after{content:":";position:absolute;right:.8mm;top:.75mm}
.kv td{vertical-align:top;padding:.75mm 0 .75mm 1mm;white-space:pre-line;overflow-wrap:anywhere;font-weight:500}
.hd-bar .kv th{padding-left:3mm}.hd-bar .kv td{padding-right:2mm}
.rtl .kv th{text-align:right;padding:.75mm 0 .75mm 4mm}
.rtl .kv th::after{right:auto;left:.8mm}
.rtl .kv td{padding:.75mm 1mm .75mm 0}
.para{padding:1mm 0;line-height:1.55;white-space:pre-line;overflow-wrap:anywhere}
.pager{width:100%;border-collapse:collapse}
.pager>thead,.pager>tfoot{display:none}
.pager>tbody>tr>td{padding:0}
@media print{
@page{size:__PAGE__;margin:0}
html{background-color:var(--paper);background-image:var(--tile);background-size:var(--pw) var(--ph);background-repeat:repeat-y}
body{background:transparent}
.sheet{width:auto;min-height:0;margin:0;padding:0;background:none}
.pager>thead{display:table-header-group}
.pager>tfoot{display:table-footer-group}
.pager .sp{height:15mm;padding:0}
.pager>tbody>tr>td{padding:0 20mm}
.pgsp{display:none!important}
}
"#;

/// On screen the page is split into A4 pages exactly like the printed output:
/// rows that would cross a page boundary are pushed to the next page.
const PAGINATE_JS: &str = r#"
(function(){
var MM=96/25.4,PH=__PH__*MM,M=15*MM;
function run(){
 var sheet=document.querySelector('.sheet');if(!sheet)return;
 [].slice.call(document.querySelectorAll('.pgsp')).forEach(function(e){e.remove();});
 sheet.style.minHeight='';
 var base=sheet.getBoundingClientRect().top+window.pageYOffset;
 var us=[].slice.call(document.querySelectorAll('[data-u]'));
 for(var i=0;i<us.length;i++){
  var u=us[i],r=u.getBoundingClientRect(),t=r.top+window.pageYOffset-base,h=r.height;
  if(u.getAttribute('data-u')==='h'&&us[i+1]){h+=us[i+1].getBoundingClientRect().height;}
  var page=Math.floor((t+1)/PH),limit=(page+1)*PH-M;
  if(t+h>limit&&t>page*PH+M+2&&h<PH-2*M){
   var push=(page+1)*PH+M-t,sp;
   if(u.tagName==='TR'){sp=document.createElement('tr');var td=document.createElement('td');td.colSpan=2;td.style.cssText='padding:0;border:0;height:'+push+'px';sp.appendChild(td);}
   else{sp=document.createElement('div');sp.style.height=push+'px';}
   sp.className='pgsp';u.parentNode.insertBefore(sp,u);
  }
 }
 var end=sheet.getBoundingClientRect().bottom+window.pageYOffset-base;
 sheet.style.minHeight=Math.max(1,Math.ceil((end+0.5)/PH))*PH+'px';
 try{window.parent.__fitPreview&&window.parent.__fitPreview();}catch(e){}
}
window.addEventListener('load',run);
if(document.fonts&&document.fonts.ready){document.fonts.ready.then(run);}
})();
"#;

fn font_stack(script: Script, serif: bool) -> String {
    let indic = match script {
        Script::Latin | Script::Devanagari => "\"Noto Sans Devanagari\",\"Nirmala UI\",\"Mangal\",\"Kohinoor Devanagari\"",
        Script::Bengali => "\"Noto Sans Bengali\",\"Nirmala UI\",\"Vrinda\",\"Kohinoor Bangla\"",
        Script::Gurmukhi => "\"Noto Sans Gurmukhi\",\"Nirmala UI\",\"Raavi\",\"Gurmukhi MN\"",
        Script::Gujarati => "\"Noto Sans Gujarati\",\"Nirmala UI\",\"Shruti\",\"Kohinoor Gujarati\"",
        Script::Odia => "\"Noto Sans Oriya\",\"Noto Sans Odia\",\"Nirmala UI\",\"Kalinga\",\"Oriya Sangam MN\"",
        Script::Tamil => "\"Noto Sans Tamil\",\"Nirmala UI\",\"Latha\",\"Tamil Sangam MN\"",
        Script::Telugu => "\"Noto Sans Telugu\",\"Nirmala UI\",\"Gautami\",\"Kohinoor Telugu\"",
        Script::Kannada => "\"Noto Sans Kannada\",\"Nirmala UI\",\"Tunga\",\"Kannada Sangam MN\"",
        Script::Malayalam => "\"Noto Sans Malayalam\",\"Nirmala UI\",\"Kartika\",\"Malayalam Sangam MN\"",
        Script::Arabic => "\"Noto Nastaliq Urdu\",\"Noto Naskh Arabic\",\"Jameel Noori Nastaleeq\",\"Segoe UI\",\"Amiri\"",
        Script::OlChiki => "\"Noto Sans Ol Chiki\",\"Nirmala UI\"",
        Script::MeiteiMayek => "\"Noto Sans Meetei Mayek\",\"Nirmala UI\"",
    };
    // Latin first so English text keeps the template's typeface; the Indic
    // family of the chosen script is the fallback for everything else.
    let latin = if serif {
        "Georgia,\"Times New Roman\""
    } else {
        "\"Segoe UI\",Roboto,Arial"
    };
    format!(
        "{latin},{indic},\"Noto Sans Devanagari\",\"Nirmala UI\",\"Noto Sans Gurmukhi\",\"Noto Naskh Arabic\",{}",
        if serif { "serif" } else { "sans-serif" }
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
    out.push_str("<div class=\"sec\"><h3 data-u=\"h\">");
    out.push_str(&escape_html(title));
    out.push_str("</h3><table class=\"kv\">");
    for (k, v) in &rows.0 {
        out.push_str("<tr data-u=\"r\"><th>");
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
    out.push_str("<div class=\"sec\"><h3 data-u=\"h\">");
    out.push_str(&escape_html(title));
    out.push_str("</h3><div class=\"para\" data-u=\"p\">");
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

fn add_extras(r: &mut Rows, xs: &[ExtraField]) {
    for x in xs.iter().take(MAX_ROWS) {
        r.add(&x.label, &x.value);
    }
}

fn join_nonempty(parts: &[&str], sep: &str) -> String {
    parts.iter().map(|p| p.trim()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(sep)
}

/// "Brother(s)" -> "Brother"
fn singular(s: &str) -> &str {
    s.trim_end_matches(')').trim_end_matches('s').trim_end_matches('(').trim()
}

fn add_siblings(r: &mut Rows, list: &[Sibling], word: &str, spouse_word: &str) {
    for (i, x) in list.iter().take(MAX_ROWS).enumerate() {
        let own = join_nonempty(&[&x.name, &if x.occupation.trim().is_empty() { String::new() } else { format!("({})", x.occupation.trim()) }], " ");
        let sp = if x.spouse.trim().is_empty() {
            String::new()
        } else {
            let o = x.spouse_occupation.trim();
            format!("{spouse_word}: {}{}", x.spouse.trim(), if o.is_empty() { String::new() } else { format!(" ({o})") })
        };
        r.add(&format!("{word} {}", i + 1), &join_nonempty(&[&own, &sp], "; "));
    }
}

/// One printed section: heading plus one `(label, value)` pair per line, or free text.
pub enum Block {
    Lines(String, Vec<(String, String)>),
    Text(String, String),
}

/// The biodata as ordered sections, shared by the HTML and plain-text outputs so
/// both always list the same fields in the same order.
pub fn sections(b: &Biodata, today: Option<&Date>) -> Vec<Block> {
    let l = labels(b.settings.language);
    let p = &b.personal;
    let mut v = Vec::new();
    fn push(v: &mut Vec<Block>, title: &str, rows: Rows) {
        if !rows.0.is_empty() {
            v.push(Block::Lines(title.to_string(), rows.0));
        }
    }

    let mut r = Rows::default();
    r.add(l.gender, gender_label(p.gender, l));
    r.add(l.dob, &dob_text(&p.dob, today, l));
    r.add(l.tob, &p.time_of_birth);
    r.add(l.pob, &p.place_of_birth);
    r.add(l.height, &p.height);
    r.add(l.weight, &p.weight);
    r.add(l.complexion, &p.complexion);
    r.add(l.body_type, &p.body_type);
    r.add(l.blood_group, &p.blood_group);
    r.add(l.marital_status, &p.marital_status);
    r.add(l.religion, &p.religion);
    r.add(l.caste, &p.caste);
    r.add(l.sub_caste, &p.sub_caste);
    r.add(l.gotra, &p.gotra);
    r.add(l.maternal_gotra, &p.maternal_gotra);
    r.add(l.mother_tongue, &p.mother_tongue);
    r.add(l.diet, &p.diet);
    r.add(l.physical_status, &p.physical_status);
    add_extras(&mut r, &b.section_extra.personal);
    push(&mut v, l.personal_details, r);

    if !b.about.about_me.trim().is_empty() {
        v.push(Block::Text(l.about_me.into(), b.about.about_me.trim().into()));
    }
    let mut r = Rows::default();
    add_extras(&mut r, &b.section_extra.about);
    push(&mut v, l.about_me, r);

    let h = &b.horoscope;
    let mut r = Rows::default();
    r.add(l.rashi, &h.rashi);
    r.add(l.nakshatra, &h.nakshatra);
    r.add(l.charan, &h.charan);
    r.add(l.manglik, &h.manglik);
    r.add(l.gan, &h.gan);
    r.add(l.nadi, &h.nadi);
    r.add(l.varna, &h.varna);
    r.add(l.kuldevta, &h.kuldevta);
    r.add(l.devak, &h.devak);
    add_extras(&mut r, &b.section_extra.horoscope);
    push(&mut v, l.horoscope_details, r);

    let e = &b.education;
    let mut r = Rows::default();
    r.add(l.qualification, &e.qualification);
    r.add(l.education_details, &e.details);
    for (i, x) in e.more.iter().take(MAX_ROWS).enumerate() {
        let v = join_nonempty(&[&x.course, &x.details], " – ");
        r.add(&format!("{} {}", l.qualification, i + 2), &v);
    }
    r.add(l.occupation, &e.occupation);
    r.add(l.company, &e.company);
    r.add(l.designation, &e.designation);
    r.add(l.income, &e.income);
    r.add(l.work_location, &e.work_location);
    add_extras(&mut r, &b.section_extra.education);
    push(&mut v, l.education_career, r);

    let f = &b.family;
    let mut r = Rows::default();
    r.add(l.father_name, &f.father_name);
    r.add(l.father_occupation, &f.father_occupation);
    r.add(l.mother_name, &f.mother_name);
    r.add(l.mother_occupation, &f.mother_occupation);
    r.add(l.brothers, &f.brothers);
    r.add(l.sisters, &f.sisters);
    add_siblings(&mut r, &f.brother_list, singular(l.brothers), "Wife");
    add_siblings(&mut r, &f.sister_list, singular(l.sisters), "Husband");
    r.add(l.family_type, &f.family_type);
    r.add(l.family_values, &f.family_values);
    r.add(l.family_status, &f.family_status);
    r.add(l.native_place, &f.native_place);
    r.add(l.maternal_uncle, &f.maternal_uncle);
    r.add(l.relatives, &f.relatives);
    r.add(l.about_family, &f.about_family);
    for (i, c) in f.children.iter().take(MAX_ROWS).enumerate() {
        r.add(&format!("Child {}", i + 1), &join_nonempty(&[&c.name, &c.details], ", "));
    }
    add_extras(&mut r, &b.section_extra.family);
    push(&mut v, l.family_details, r);

    if !b.about.expectations.trim().is_empty() {
        v.push(Block::Text(l.expectations.into(), b.about.expectations.trim().into()));
    }
    let mut r = Rows::default();
    add_extras(&mut r, &b.section_extra.expectations);
    push(&mut v, l.expectations, r);

    let mut r = Rows::default();
    for x in &b.extra {
        r.add(&x.label, &x.value);
    }
    push(&mut v, l.additional_details, r);

    let c = &b.contact;
    let mut r = Rows::default();
    r.add(l.contact_person, &c.contact_person);
    r.add(l.contact_relation, &c.relation);
    r.add(l.mobile, &c.mobile);
    r.add(l.alt_mobile, &c.alt_mobile);
    r.add(l.whatsapp, &c.whatsapp);
    r.add(l.email, &c.email);
    r.add(l.address, &c.address);
    add_extras(&mut r, &b.section_extra.contact);
    push(&mut v, l.contact_details, r);
    v
}

/// Plain-text version (WhatsApp/SMS friendly): one `Label: value` per line.
pub fn render_text(b: &Biodata, today: Option<&Date>) -> String {
    let l = labels(b.settings.language);
    let mut out = String::new();
    if let Some(t) = b.settings.invocation.text(&b.settings.custom_invocation) {
        out.push_str(&t);
        out.push('\n');
    }
    out.push_str(l.title);
    let n = b.personal.full_name.trim();
    if !n.is_empty() {
        out.push_str(" – ");
        out.push_str(n);
    }
    out.push_str("\n\n");
    for blk in sections(b, today) {
        match blk {
            Block::Lines(t, rows) => {
                out.push_str(&format!("*{t}*\n"));
                for (k, v) in rows {
                    out.push_str(&format!("{k}: {}\n", v.replace('\n', ", ")));
                }
            }
            Block::Text(t, body) => {
                out.push_str(&format!("*{t}*\n{body}\n"));
            }
        }
        out.push('\n');
    }
    out.trim_end().to_string() + "\n"
}

fn artwork_allowed(b: &Biodata) -> bool {
    b.settings.artwork
        && !matches!(
            b.settings.invocation,
            Invocation::IkOnkar | Invocation::Bismillah
        )
}

fn emblem_html(d: &Design, artwork: bool) -> (String, f32) {
    match (artwork, d.emblem) {
        (true, Some((m, color, h))) => (
            format!(
                "<img class=\"emblem\" alt=\"\" src=\"{}\">",
                assets::emblem_uri(m, color)
            ),
            h,
        ),
        _ => (String::new(), 0.0),
    }
}

/// Render a complete HTML document. Pass `today` to show the age next to the
/// date of birth; pass `None` to omit it.
pub fn render_html(b: &Biodata, today: Option<&Date>) -> String {
    let lang = b.settings.language;
    let script = lang.script();
    let l = labels(lang);
    let d = resolve(&b.settings);
    let p = &b.personal;
    let artwork = artwork_allowed(b);
    let name = p.full_name.trim();
    let (emblem, emb_h) = emblem_html(&d, artwork);
    let fs: f32 = b.settings.font_size.scale();
    let (pw, ph) = b.settings.paper.mm();

    let mut html = String::with_capacity(32 * 1024);
    html.push_str("<!DOCTYPE html>\n<html lang=\"");
    html.push_str(lang.code());
    html.push('"');
    if lang.is_rtl() {
        html.push_str(" dir=\"rtl\"");
    }
    html.push_str("><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>");
    html.push_str(&escape_html(&if name.is_empty() {
        l.title.to_string()
    } else {
        format!("{} – {}", l.title, name)
    }));
    html.push_str("</title><style>:root{");
    for (k, v) in [
        ("paper", d.paper),
        ("desk", d.desk),
        ("text", d.text),
        ("label", d.label),
        ("title", d.title),
        ("accent", d.accent),
        ("h-fg", d.h_fg),
        ("h-bg", d.h_bg),
    ] {
        html.push_str(&format!("--{k}:{v};"));
    }
    html.push_str(&format!(
        "--fs:{fs};--emb-h:{emb_h}mm;--pw:{pw}mm;--ph:{ph}mm;--font:{};--tile:{};}}",
        font_stack(script, d.serif),
        page_tile(&d, artwork)
    ));
    html.push_str(&SCREEN_CSS.replace("__PAGE__", b.settings.paper.css()));
    html.push_str("</style></head><body class=\"");
    html.push_str(d.heading.class());
    if script == Script::Latin {
        html.push_str(" latin");
    }
    if lang.is_rtl() {
        html.push_str(" rtl");
    }
    html.push_str("\"><div class=\"sheet\">");
    html.push_str("<table class=\"pager\"><thead><tr><td class=\"sp\"></td></tr></thead><tfoot><tr><td class=\"sp\"></td></tr></tfoot><tbody><tr><td>");

    html.push_str(&emblem);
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

    let blocks = sections(b, today);
    let photo = if b.settings.with_photo {
        let mut s = String::from("<div class=\"photo\"><div class=\"box\">");
        match p.photo.as_deref().and_then(safe_photo) {
            Some(src) => {
                s.push_str("<img alt=\"");
                s.push_str(&escape_html(l.photo_alt));
                s.push_str("\" src=\"");
                s.push_str(src);
                s.push_str("\">");
            }
            None => {
                s.push_str("<div class=\"ph\">");
                s.push_str(&escape_html(l.photo_alt));
                s.push_str("</div>");
            }
        }
        s.push_str("</div></div>");
        s
    } else {
        String::new()
    };

    for (i, blk) in blocks.iter().enumerate() {
        // The photograph sits beside the first section (personal details).
        let beside = i == 0 && !photo.is_empty();
        if beside {
            html.push_str("<div class=\"top\"><div class=\"main\">");
        }
        match blk {
            Block::Lines(t, rows) => kv_section(&mut html, t, &Rows(rows.clone())),
            Block::Text(t, body) => para_section(&mut html, t, body),
        }
        if beside {
            html.push_str("</div>");
            html.push_str(&photo);
            html.push_str("</div>");
        }
    }
    if blocks.is_empty() && !photo.is_empty() {
        html.push_str(&photo);
    }

    html.push_str("</td></tr></tbody></table></div><script>");
    html.push_str(&PAGINATE_JS.replace("__PH__", &ph.to_string()));
    html.push_str("</script></body></html>");
    html
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Invocation, Language, TemplateKind};
    use crate::sample::sample;

    fn today() -> Date {
        Date::new(2026, 12, 9).unwrap()
    }

    #[test]
    fn theme_and_art_choices_change_output() {
        use crate::model::{Art, ColorTheme};
        let base = render_html(&sample(), None);
        let mut b = sample();
        b.settings.theme = ColorTheme::Purple;
        let themed = render_html(&b, None);
        assert_ne!(base, themed);
        assert!(themed.contains("#5b2a86") || themed.contains("#3f1d63"));
        for t in TemplateKind::ALL {
            for th in ColorTheme::ALL {
                let mut b = sample();
                b.settings.template = t;
                b.settings.theme = th;
                assert!(render_html(&b, None).contains("</html>"));
            }
        }
        let mut b = sample();
        b.settings.emblem_art = Art::None;
        assert!(!render_html(&b, None).contains("class=\"emblem\""));
        b.settings.emblem_art = Art::Painting;
        assert!(render_html(&b, None).contains("class=\"emblem\""));
    }

    #[test]
    fn every_art_choice_renders() {
        use crate::model::Art;
        for a in Art::ALL.into_iter().chain(Art::generated()).chain(Art::tinted()) {
            let mut b = sample();
            b.settings.emblem_art = a;
            b.settings.watermark_art = a;
            let h = render_html(&b, None);
            assert!(h.contains("</html>"), "{a:?}");
            if a.is_vector() && a != Art::None && a != Art::Template {
                assert!(crate::design::art_preview_uri(a).unwrap().starts_with("data:image/svg+xml"));
            }
        }
    }

    #[test]
    fn letter_paper_sets_page_size() {
        let mut b = sample();
        b.settings.paper = crate::model::PaperSize::Letter;
        let h = render_html(&b, None);
        assert!(h.contains("215.9mm"));
        assert!(h.to_lowercase().contains("size:letter") || h.contains("size: letter"));
        assert!(!h.contains("__PAGE__"));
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
                assert!(h.contains(crate::design::design(t).accent));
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
        assert!(render_html(&b, None).contains("<img alt=\"Photograph\""));
        b.personal.photo = Some("javascript:alert(1)".into());
        assert!(!render_html(&b, None).contains("<img alt=\"Photograph\""));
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

    #[test]
    fn one_field_per_line_grouped_by_section() {
        let h = render_html(&sample(), None);
        let rows = h.matches("<tr data-u=\"r\">").count();
        let ths = h.matches("<th>").count();
        assert_eq!(rows, ths);
        assert!(rows > 25);
        // headings precede their rows and sections keep the canonical order
        let pos = |s: &str| h.find(s).unwrap();
        assert!(pos("Personal Details") < pos("Horoscope Details"));
        assert!(pos("Horoscope Details") < pos("Education &amp; Profession"));
        assert!(pos("Education &amp; Profession") < pos("Family Details"));
        assert!(pos("Family Details") < pos("Contact Details"));
    }

    #[test]
    fn photo_layout_switch() {
        let mut b = sample();
        b.settings.with_photo = true;
        let with = render_html(&b, None);
        assert!(with.contains("class=\"photo\"") && with.contains("class=\"ph\""));
        b.settings.with_photo = false;
        assert!(!render_html(&b, None).contains("class=\"photo\""));
    }

    #[test]
    fn artwork_follows_invocation_and_switch() {
        let mut b = sample();
        b.settings.template = TemplateKind::NavyGold;
        assert!(render_html(&b, None).contains("class=\"emblem\""));
        b.settings.artwork = false;
        assert!(!render_html(&b, None).contains("class=\"emblem\""));
        b.settings.artwork = true;
        b.settings.invocation = Invocation::IkOnkar;
        assert!(!render_html(&b, None).contains("class=\"emblem\""));
    }

    #[test]
    fn plain_text_export() {
        let t = render_text(&sample(), Some(&today()));
        assert!(t.contains("*Personal Details*"));
        assert!(t.contains("Date of Birth: 14/08/1998 (28 yrs)"));
        assert!(t.contains("Father's Name: Shri Rakesh Verma"));
        assert!(t.lines().all(|l| !l.contains('\t')));
    }

    #[test]
    fn every_language_has_translated_headings() {
        for lang in Language::ALL {
            let l = labels(lang);
            assert!(!l.name.is_empty() && !l.personal_details.is_empty(), "{lang:?}");
            if lang.has_native_labels() {
                assert_ne!(l.title, labels(Language::English).title, "{lang:?}");
            }
            let mut b = sample();
            b.settings.language = lang;
            let h = render_html(&b, Some(&today()));
            assert!(h.contains(&format!("lang=\"{}\"", lang.code())));
            assert_eq!(h.contains("dir=\"rtl\""), lang.is_rtl());
        }
    }

    #[test]
    fn new_family_education_and_extra_rows_print() {
        use crate::model::{Child, EduEntry, ExtraField, Sibling};
        let mut b = sample();
        b.education.more.push(EduEntry { course: "MBA".into(), details: "IIM Lucknow, 2022".into() });
        b.family.brother_list.push(Sibling { name: "Rohit".into(), occupation: "Doctor".into(), spouse: "Neha".into(), spouse_occupation: "Teacher".into() });
        b.family.sister_list.push(Sibling { name: "Riya".into(), spouse: "Karan".into(), spouse_occupation: "Engineer".into(), ..Default::default() });
        b.family.children.push(Child { name: "Aarav".into(), details: "5 yrs".into() });
        b.section_extra.personal.push(ExtraField { label: "Hobbies".into(), value: "Cricket".into() });
        b.section_extra.contact.push(ExtraField { label: "Best time to call".into(), value: "Evening".into() });
        let t = render_text(&b, None);
        for want in ["MBA – IIM Lucknow, 2022", "Rohit (Doctor); Wife: Neha (Teacher)", "Husband: Karan (Engineer)", "Aarav, 5 yrs", "Hobbies: Cricket", "Best time to call: Evening"] {
            assert!(t.contains(want), "missing {want}\n{t}");
        }
        let h = render_html(&b, None);
        assert!(h.contains("Hobbies") && h.contains("Neha"));
    }
}
