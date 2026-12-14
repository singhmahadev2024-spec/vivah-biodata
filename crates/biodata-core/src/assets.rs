//! Built-in artwork. Line-art motifs are vector paths (traced from the supplied
//! artwork) so they stay sharp at any print size and can be re-coloured; the two
//! coloured paintings are upscaled WebP images.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    /// Solid ornamental Ganesha (vector).
    Solid,
    /// Elegant single-line Ganesha face (vector).
    Line,
    /// Fine-line Ganesha seated on a lotus (vector).
    Lotus,
    /// Turbaned line-art Ganesha on lotus (vector).
    Turban,
    /// Small seated line-art Ganesha (vector).
    Seated,
    /// Coloured painting (raster).
    Painting,
    /// Ganesha on a banyan leaf (raster).
    Leaf,
    /// Festive yellow banner with shloka (vector, multi-colour).
    Banner,
    /// Hanging marigold strands (vector).
    Garland,
    /// Ornate Ganesha inside a dotted double ring (vector).
    Medallion,
    /// Line-art Ganesha inside a temple arch (vector).
    Arch,
    /// Seated Ganesha ringed by lotus petals (vector).
    Petals,
    /// Turbaned Ganesha flanked by two swastikas (vector).
    Flanked,
    /// Ganesha ringed by sun rays (vector).
    Rays,
    /// Ganesha inside a lotus mandala (vector).
    Mandala,
    /// Ganesha under a lotus halo (vector).
    Halo,
    /// Ganesha in a scalloped temple frame (vector).
    Shrine,
    /// One of twenty decorated designs (vector).
    Decor(crate::ornaments::Decor),
    /// One of 100 generated decorated designs (vector), index 0..100.
    Gen(u8),
    /// One of 100 coloured decorated designs (vector), index 0..100.
    GenTint(u8),
}

const SOLID: &str = include_str!("../../../assets/motifs/m1.svg");
const LINE: &str = include_str!("../../../assets/motifs/m19.svg");
const LOTUS: &str = include_str!("../../../assets/motifs/m18.svg");
const TURBAN: &str = include_str!("../../../assets/motifs/m12.svg");
const SEATED: &str = include_str!("../../../assets/motifs/m4.svg");
const BANNER: &str = include_str!("../../../assets/motifs/m20.svg");
const GARLAND: &str = include_str!("../../../assets/motifs/m5.svg");
const PAINTING: &[u8] = include_bytes!("../../../assets/motifs/m2.webp");
const LEAF: &[u8] = include_bytes!("../../../assets/motifs/m17.webp");

fn vector_src(m: Motif) -> Option<&'static str> {
    match m {
        Motif::Solid => Some(SOLID),
        Motif::Line => Some(LINE),
        Motif::Lotus => Some(LOTUS),
        Motif::Turban => Some(TURBAN),
        Motif::Seated => Some(SEATED),
        Motif::Banner => Some(BANNER),
        Motif::Garland => Some(GARLAND),
        Motif::Painting | Motif::Leaf => None,
        Motif::Medallion | Motif::Arch | Motif::Petals | Motif::Flanked | Motif::Rays | Motif::Mandala | Motif::Halo | Motif::Shrine | Motif::Decor(_) | Motif::Gen(_) | Motif::GenTint(_) => None,
    }
}

/// Place a vector motif inside a box of the composite canvas.
pub(crate) fn nest(m: Motif, x: f32, y: f32, w: f32, h: f32) -> String {
    let (vw, vh, inner) = vector_parts(m).expect("base motif");
    // keep aspect ratio, centred in the box
    let k = (w / vw).min(h / vh);
    let (rw, rh) = (vw * k, vh * k);
    format!(
        "<svg x=\"{}\" y=\"{}\" width=\"{rw}\" height=\"{rh}\" viewBox=\"0 0 {vw} {vh}\">{inner}</svg>",
        x + (w - rw) / 2.0,
        y + (h - rh) / 2.0
    )
}

fn swastika(x: f32, y: f32, k: f32) -> String {
    let r = |rx: f32, ry: f32, rw: f32, rh: f32| {
        format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#000\"/>",
            x + rx * k, y + ry * k, rw * k, rh * k
        )
    };
    [
        r(10.0, 45.0, 80.0, 10.0), r(45.0, 10.0, 10.0, 80.0), r(50.0, 10.0, 40.0, 10.0),
        r(80.0, 50.0, 10.0, 40.0), r(10.0, 80.0, 40.0, 10.0), r(10.0, 10.0, 10.0, 40.0),
    ]
    .concat()
}

fn ring(cx: f32, cy: f32, ro: f32, ri: f32) -> String {
    format!(
        "<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M{} {cy}a{ro} {ro} 0 1 0 {} 0a{ro} {ro} 0 1 0 {} 0ZM{} {cy}a{ri} {ri} 0 1 0 {} 0a{ri} {ri} 0 1 0 {} 0Z\"/>",
        cx - ro, 2.0 * ro, -2.0 * ro, cx - ri, 2.0 * ri, -2.0 * ri
    )
}

fn composite(m: Motif) -> Option<(f32, f32, String)> {
    match m {
        Motif::Medallion => {
            let mut g = String::from("<g>");
            g.push_str(&ring(350.0, 350.0, 340.0, 328.0));
            g.push_str(&ring(350.0, 350.0, 314.0, 310.0));
            for i in 0..40 {
                let a = (i as f32) * std::f32::consts::TAU / 40.0;
                g.push_str(&format!(
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.5\" fill=\"#000\"/>",
                    350.0 + 292.0 * a.cos(), 350.0 + 292.0 * a.sin()
                ));
            }
            g.push_str(&nest(Motif::Solid, 110.0, 110.0, 480.0, 480.0));
            g.push_str("</g>");
            Some((700.0, 700.0, g))
        }
        Motif::Arch => {
            let mut g = String::from("<g>");
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M20 750V290a280 280 0 0 1 560 0V750ZM36 734V290a264 264 0 0 1 528 0V734Z\"/>");
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M56 714V290a244 244 0 0 1 488 0V714ZM60 710V290a240 240 0 0 1 480 0V710Z\"/>");
            g.push_str("<path fill=\"#000\" d=\"M300 -2l16 22-16 22-16-22Z\"/>");
            g.push_str(&nest(Motif::Line, 55.0, 150.0, 490.0, 520.0));
            g.push_str("<rect x=\"20\" y=\"742\" width=\"560\" height=\"10\" fill=\"#000\"/></g>");
            Some((600.0, 760.0, g))
        }
        Motif::Petals => {
            let mut g = String::from("<g>");
            for i in 0..24 {
                let a = i as f32 * 15.0;
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({a} 350 350)\" d=\"M350 18c22 28 26 58 0 90c-26-32-22-62 0-90Z\"/>"
                ));
            }
            for i in 0..24 {
                let a = i as f32 * 15.0 + 7.5;
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({a} 350 350)\" d=\"M350 60c12 16 14 32 0 50c-14-18-12-34 0-50Z\"/>"
                ));
            }
            g.push_str(&ring(350.0, 350.0, 226.0, 220.0));
            g.push_str(&nest(Motif::Seated, 150.0, 150.0, 400.0, 400.0));
            g.push_str("</g>");
            Some((700.0, 700.0, g))
        }
        Motif::Flanked => {
            let mut g = String::from("<g>");
            g.push_str(&swastika(30.0, 200.0, 1.6));
            g.push_str(&swastika(710.0, 200.0, 1.6));
            g.push_str(&nest(Motif::Turban, 220.0, 0.0, 460.0, 560.0));
            g.push_str("</g>");
            Some((900.0, 560.0, g))
        }
        Motif::Rays => {
            let mut g = String::from("<g>");
            for i in 0..36 {
                let a = i as f32 * 10.0;
                let (l, w) = if i % 2 == 0 { (120.0, 9.0) } else { (70.0, 6.0) };
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({a} 350 350)\" d=\"M{} {}l{w} {l}h-{}Z\"/>",
                    350.0 - w / 2.0, 350.0 - 335.0, w
                ));
            }
            g.push_str(&ring(350.0, 350.0, 205.0, 198.0));
            g.push_str(&nest(Motif::Line, 150.0, 140.0, 400.0, 420.0));
            g.push_str("</g>");
            Some((700.0, 700.0, g))
        }
        Motif::Mandala => {
            let mut g = String::from("<g>");
            for (n, r, k) in [(16, 330.0, 1.0f32), (12, 270.0, 0.8), (8, 215.0, 0.6)] {
                for i in 0..n {
                    let a = i as f32 * 360.0 / n as f32;
                    g.push_str(&format!(
                        "<path fill=\"#000\" transform=\"rotate({a} 350 350)\" d=\"M350 {}c{} {} {} {} 0 {}c-{} -{} -{} -{} 0 -{}Z\"/>",
                        350.0 - r, 26.0 * k, 24.0 * k, 28.0 * k, 54.0 * k, 78.0 * k, 26.0 * k, 24.0 * k, 28.0 * k, 54.0 * k, 78.0 * k
                    ));
                }
            }
            g.push_str(&ring(350.0, 350.0, 165.0, 158.0));
            g.push_str(&nest(Motif::Solid, 210.0, 210.0, 280.0, 280.0));
            g.push_str("</g>");
            Some((700.0, 700.0, g))
        }
        Motif::Halo => {
            let mut g = String::from("<g>");
            g.push_str(&ring(300.0, 260.0, 250.0, 242.0));
            g.push_str(&ring(300.0, 260.0, 226.0, 222.0));
            for i in 0..9 {
                let a = -80.0 + i as f32 * 20.0;
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({a} 300 260)\" d=\"M300 -8c20 22 22 46 0 70c-22-24-20-48 0-70Z\"/>"
                ));
            }
            g.push_str(&nest(Motif::Lotus, 80.0, 90.0, 440.0, 560.0));
            g.push_str("</g>");
            Some((600.0, 680.0, g))
        }
        Motif::Shrine => {
            let mut g = String::from("<g>");
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M30 720V300c0-40 30-60 60-60 0-60 50-90 90-90 20-60 80-90 120-90s100 30 120 90c40 0 90 30 90 90 30 0 60 20 60 60V720ZM46 704V300c0-30 20-44 50-44 6 0 10-6 10-12 0-50 40-78 80-78 14 0 22-8 26-18 14-46 54-72 88-72s74 26 88 72c4 10 12 18 26 18 40 0 80 28 80 78 0 6 4 12 10 12 30 0 50 14 50 44V704Z\"/>");
            g.push_str(&nest(Motif::Line, 100.0, 190.0, 400.0, 500.0));
            g.push_str("</g>");
            Some((600.0, 730.0, g))
        }
        Motif::Decor(d) => Some(crate::ornaments::build(d)),
        Motif::Gen(i) => Some(crate::ornaments::build_gen(i)),
        Motif::GenTint(i) => Some(crate::ornaments::build_tint(i)),
        _ => None,
    }
}

/// `(width, height, inner <g> markup)` of a vector motif, in its own units.
pub fn vector_parts(m: Motif) -> Option<(f32, f32, std::borrow::Cow<'static, str>)> {
    if let Some((w, h, g)) = composite(m) {
        return Some((w, h, g.into()));
    }
    let s = vector_src(m)?;
    let vb = s.find("viewBox=\"0 0 ")? + 13;
    let rest = &s[vb..];
    let end = rest.find('"')?;
    let mut it = rest[..end].split_whitespace();
    let w: f32 = it.next()?.parse().ok()?;
    let h: f32 = it.next()?.parse().ok()?;
    let g0 = s.find("<g")?;
    let g1 = s.rfind("</g>")? + 4;
    Some((w, h, s[g0..g1].into()))
}

pub fn is_vector(m: Motif) -> bool {
    vector_src(m).is_some() || composite(m).is_some()
}

/// Inner markup with the fill replaced by `color` at `opacity`.
pub fn tinted(inner: &str, color: &str, opacity: f32) -> String {
    inner.replace(
        "fill=\"#000\"",
        &format!("fill=\"{color}\" fill-opacity=\"{opacity}\""),
    )
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

/// Percent-encode an SVG for use inside `url("data:image/svg+xml,…")`.
/// The SVG must use single quotes only.
pub fn svg_data_uri(svg: &str) -> String {
    let mut o = String::with_capacity(svg.len() + svg.len() / 8);
    o.push_str("data:image/svg+xml,");
    for c in svg.chars() {
        match c {
            '%' => o.push_str("%25"),
            '#' => o.push_str("%23"),
            '<' => o.push_str("%3C"),
            '>' => o.push_str("%3E"),
            '"' => o.push('\''),
            '\n' | '\r' | '\t' => o.push(' '),
            _ => o.push(c),
        }
    }
    o
}

/// `data:` URL of the motif, drawn in `color`, for use as an `<img src>`.
pub fn emblem_uri(m: Motif, color: &str) -> String {
    match vector_parts(m) {
        Some((w, h, inner)) => {
            let svg = format!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 {w} {h}'>{}</svg>",
                tinted(&inner, color, 1.0).replace('"', "'")
            );
            svg_data_uri(&svg)
        }
        None => {
            let bytes = if m == Motif::Leaf { LEAF } else { PAINTING };
            format!("data:image/webp;base64,{}", base64(bytes))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_reference() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn vector_motifs_parse() {
        for m in [Motif::Solid, Motif::Line, Motif::Lotus, Motif::Turban, Motif::Seated, Motif::Banner, Motif::Garland] {
            let (w, h, inner) = vector_parts(m).unwrap();
            assert!(w > 10.0 && h > 10.0, "{m:?}");
            assert!(inner.starts_with("<g") && inner.contains("<path"));
            if m != Motif::Banner {
                assert!(tinted(&inner, "#123456", 0.5).contains("#123456"));
            }
        }
        assert!(vector_parts(Motif::Painting).is_none());
        assert!(emblem_uri(Motif::Leaf, "#000").starts_with("data:image/webp;base64,"));
        assert!(!emblem_uri(Motif::Line, "#c9a227").contains('#'));
    }
}
