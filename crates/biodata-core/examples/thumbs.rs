//! Writes one HTML per template and photo layout for thumbnail generation.
//!
//!     cargo run -p biodata-core --example thumbs -- out_dir avatar.png

use biodata_core::assets::base64;
use biodata_core::{render_html, sample, Date, TemplateKind};
use std::{env, fs, path::PathBuf};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let out = PathBuf::from(&args[0]);
    let avatar = fs::read(&args[1]).expect("avatar");
    fs::create_dir_all(&out).unwrap();
    let today = Date::parse("10/12/2026");
    for t in TemplateKind::ALL {
        for (suffix, with_photo) in [("photo", true), ("plain", false)] {
            let mut b = sample();
            b.settings.template = t;
            b.settings.with_photo = with_photo;
            b.personal.photo = Some(format!("data:image/png;base64,{}", base64(&avatar)));
            fs::write(out.join(format!("{}-{suffix}.html", t.id())), render_html(&b, today.as_ref())).unwrap();
        }
    }
}
