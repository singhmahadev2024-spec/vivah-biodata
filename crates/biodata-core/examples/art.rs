//! Writes a contact sheet of every Ganesha artwork: `cargo run -p biodata-core --example art -- art.html`
use biodata_core::design::art_preview_uri;
use biodata_core::Art;

fn main() {
    let out = std::env::args().nth(1).expect("output.html");
    let mut h = String::from("<body style='margin:0;background:#fff;display:flex;flex-wrap:wrap;gap:16px;padding:16px;font:12px sans-serif'>");
    for a in Art::ALL {
        if let Some(u) = art_preview_uri(a) {
            h.push_str(&format!("<figure style='margin:0;text-align:center'><img src=\"{u}\" height=180><br>{}</figure>", a.label()));
        }
    }
    std::fs::write(out, h).unwrap();
}
