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
    }
}

/// `(width, height, inner <g> markup)` of a vector motif, in its own units.
pub fn vector_parts(m: Motif) -> Option<(f32, f32, &'static str)> {
    let s = vector_src(m)?;
    let vb = s.find("viewBox=\"0 0 ")? + 13;
    let rest = &s[vb..];
    let end = rest.find('"')?;
    let mut it = rest[..end].split_whitespace();
    let w: f32 = it.next()?.parse().ok()?;
    let h: f32 = it.next()?.parse().ok()?;
    let g0 = s.find("<g")?;
    let g1 = s.rfind("</g>")? + 4;
    Some((w, h, &s[g0..g1]))
}

pub fn is_vector(m: Motif) -> bool {
    vector_src(m).is_some()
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
                tinted(inner, color, 1.0).replace('"', "'")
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
                assert!(tinted(inner, "#123456", 0.5).contains("#123456"));
            }
        }
        assert!(vector_parts(Motif::Painting).is_none());
        assert!(emblem_uri(Motif::Leaf, "#000").starts_with("data:image/webp;base64,"));
        assert!(!emblem_uri(Motif::Line, "#c9a227").contains('#'));
    }
}
