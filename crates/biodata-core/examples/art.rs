//! Contact sheet of Ganesha artwork: `cargo run -p biodata-core --example art -- art.html [gen]`
use biodata_core::design::art_preview_uri;
use biodata_core::Art;

fn main() {
    let mut a = std::env::args().skip(1);
    let out = a.next().expect("output.html");
    let gen = a.next().as_deref() == Some("gen");
    let list: Vec<Art> = if gen { Art::generated().collect() } else { Art::ALL.to_vec() };
    let mut h = String::from("<body style='margin:0;background:#fff;display:flex;flex-wrap:wrap;gap:8px;padding:8px;font:10px sans-serif'>");
    for a in list {
        if let Some(u) = art_preview_uri(a) {
            h.push_str(&format!("<figure style='margin:0;text-align:center;width:112px'><img src=\"{u}\" style='height:100px;max-width:112px;object-fit:contain'><br>{}</figure>", a.name()));
        }
    }
    std::fs::write(out, h).unwrap();
}
