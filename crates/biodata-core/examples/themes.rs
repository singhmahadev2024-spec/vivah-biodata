//! Writes the sample in every colour theme (for visual checks): `cargo run -p biodata-core --example themes -- out_dir`
use biodata_core::{render_html, sample, ColorTheme, Date, TemplateKind};
use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::args().nth(1).expect("out_dir"));
    fs::create_dir_all(&out).unwrap();
    let today = Date::parse("10/12/2026");
    for t in [TemplateKind::RoyalMaroon, TemplateKind::SaffronMarigold, TemplateKind::TurquoiseTile] {
        for th in ColorTheme::ALL {
            let mut b = sample();
            b.settings.template = t;
            b.settings.theme = th;
            fs::write(out.join(format!("{}-{:?}.html", t.id(), th)), render_html(&b, today.as_ref())).unwrap();
        }
    }
}
