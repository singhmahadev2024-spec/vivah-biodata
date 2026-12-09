//! Headless export: renders the sample biodata (or a saved .json) in every
//! template and language.
//!
//!     cargo run -p biodata-core --example export -- out_dir [saved.json] [DD/MM/YYYY today]

use biodata_core::{render_html, sample, Biodata, Date, Language, TemplateKind};
use std::{env, fs, path::PathBuf};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let out = PathBuf::from(args.first().map(String::as_str).unwrap_or("export"));
    let base = match args.get(1).filter(|p| !p.is_empty()) {
        Some(p) => Biodata::from_json(&fs::read_to_string(p).expect("cannot read json"))
            .expect("invalid biodata json"),
        None => sample(),
    };
    let today = args.get(2).and_then(|s| Date::parse(s));
    fs::create_dir_all(&out).expect("cannot create output dir");

    for t in TemplateKind::ALL {
        for lang in Language::ALL {
            let mut b = base.clone();
            b.settings.template = t;
            b.settings.language = lang;
            let name = format!("{:?}-{}.html", t, lang.code());
            fs::write(out.join(&name), render_html(&b, today.as_ref())).expect("write failed");
            println!("wrote {}", out.join(name).display());
        }
    }
}
