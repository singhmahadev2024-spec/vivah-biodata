//! Visual design of every template: colours, headings, page frame and artwork.
//! The page decoration is a single SVG tile exactly one A4 page tall, repeated
//! down the page, so the border and watermark appear on every printed page.

use crate::assets::{self, Motif};
use crate::model::TemplateKind;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Heading {
    /// Filled colour bar.
    Bar,
    /// Underline in the accent colour.
    Line,
    /// Spaced capitals with a thin rule.
    Caps,
    /// Vertical accent bar on the left.
    Left,
    /// Centred, underlined.
    Centre,
}

impl Heading {
    pub fn class(self) -> &'static str {
        match self {
            Heading::Bar => "hd-bar",
            Heading::Line => "hd-line",
            Heading::Caps => "hd-caps",
            Heading::Left => "hd-left",
            Heading::Centre => "hd-centre",
        }
    }
}

#[derive(Clone, Copy)]
pub enum Paper {
    Flat,
    /// Radial: centre colour, edge colour.
    Vignette(&'static str, &'static str),
    /// Soft diagonal wash between two colours.
    Wash(&'static str, &'static str),
}

#[derive(Clone, Copy)]
pub enum Frame {
    None,
    Thin(&'static str),
    ThinDouble(&'static str, &'static str),
    /// Double rule with diamond corners: (primary, accent).
    Diamond(&'static str, &'static str),
    /// Scroll-work corners: (colour, scale).
    Corners(&'static str, f32),
    /// Nested diamonds at the corners: (navy, gold).
    NavyDiamonds(&'static str, &'static str),
    /// Row of coloured tiles: (a, b, c).
    Tiles(&'static str, &'static str, &'static str),
    /// Gold pattern band top and bottom on a deep page: (gold).
    Band(&'static str),
    /// Hanging marigold strands along the top plus a thin rule: (strand colour, rule colour).
    Garland(&'static str, &'static str),
}

pub struct Design {
    pub paper: &'static str,
    pub paper_style: Paper,
    pub desk: &'static str,
    pub text: &'static str,
    /// Field labels.
    pub label: &'static str,
    /// BIODATA title and invocation.
    pub title: &'static str,
    pub accent: &'static str,
    pub h_fg: &'static str,
    pub h_bg: &'static str,
    pub heading: Heading,
    pub frame: Frame,
    /// (motif, colour, opacity, width in mm)
    pub watermark: Option<(Motif, &'static str, f32, f32)>,
    /// (motif, colour, height in mm)
    pub emblem: Option<(Motif, &'static str, f32)>,
    pub serif: bool,
}

pub fn design(t: TemplateKind) -> Design {
    use TemplateKind::*;
    let base = Design {
        paper: "#ffffff",
        paper_style: Paper::Flat,
        desk: "#e9e6df",
        text: "#222222",
        label: "#222222",
        title: "#222222",
        accent: "#888888",
        h_fg: "#222222",
        h_bg: "transparent",
        heading: Heading::Line,
        frame: Frame::None,
        watermark: None,
        emblem: None,
        serif: false,
    };
    match t {
        RoyalMaroon => Design {
            paper: "#5f1325",
            paper_style: Paper::Vignette("#701a2e", "#4e0e1d"),
            desk: "#2d1a1f",
            text: "#fff4e0",
            label: "#f6d79b",
            title: "#f2b45a",
            accent: "#d9a441",
            h_fg: "#f2b45a",
            heading: Heading::Line,
            frame: Frame::Band("#d9a441"),
            watermark: Some((Motif::Line, "#f2b45a", 0.07, 130.0)),
            emblem: Some((Motif::Line, "#f2b45a", 24.0)),
            serif: true,
            ..base
        },
        HeritageParchment => Design {
            paper: "#f1dfbb",
            paper_style: Paper::Vignette("#f8ebcf", "#e2c796"),
            desk: "#d9ccb2",
            text: "#3b2a14",
            label: "#6b4a1a",
            title: "#7a5320",
            accent: "#b98a45",
            h_fg: "#6b4a1a",
            heading: Heading::Caps,
            frame: Frame::ThinDouble("#b98a45", "#d3b27a"),
            watermark: Some((Motif::Lotus, "#a8782f", 0.17, 150.0)),
            serif: true,
            ..base
        },
        SaffronMarigold => Design {
            paper: "#fff6e3",
            desk: "#efe3cc",
            text: "#3a2512",
            label: "#9a3412",
            title: "#c2410c",
            accent: "#f59e0b",
            h_fg: "#ffffff",
            h_bg: "#c2410c",
            heading: Heading::Bar,
            frame: Frame::Diamond("#c2410c", "#f59e0b"),
            watermark: Some((Motif::Solid, "#f59e0b", 0.07, 130.0)),
            emblem: Some((Motif::Turban, "#d9480f", 26.0)),
            ..base
        },
        EmeraldTemple => Design {
            paper: "#fbfaf0",
            desk: "#dfe5da",
            text: "#1f2a24",
            label: "#0f5132",
            title: "#0f5132",
            accent: "#b8860b",
            h_fg: "#f6e7b4",
            h_bg: "#0f5132",
            heading: Heading::Bar,
            frame: Frame::Diamond("#0f5132", "#b8860b"),
            emblem: Some((Motif::Leaf, "#000", 28.0)),
            serif: true,
            ..base
        },
        ClassicMinimal => Design {
            frame: Frame::Thin("#222222"),
            serif: true,
            accent: "#444444",
            ..base
        },
        IvoryGold => Design {
            paper: "#fffdf6",
            desk: "#ece8dc",
            text: "#2b2118",
            label: "#6e4a14",
            title: "#7a4a12",
            accent: "#b8892b",
            h_fg: "#7a4a12",
            heading: Heading::Caps,
            frame: Frame::Corners("#b8892b", 1.0),
            emblem: Some((Motif::Line, "#b8892b", 22.0)),
            serif: true,
            ..base
        },
        RoseBlossom => Design {
            paper: "#fbe9e8",
            paper_style: Paper::Wash("#fdf3f1", "#f2c3c8"),
            desk: "#e8d4d4",
            text: "#35202a",
            label: "#6d2d41",
            title: "#8c3b4a",
            accent: "#c28a3b",
            h_fg: "#8c3b4a",
            heading: Heading::Left,
            frame: Frame::Corners("#d98a96", 1.1),
            emblem: Some((Motif::Painting, "#000", 26.0)),
            ..base
        },
        BlushOrnate => Design {
            paper: "#fce6e8",
            desk: "#eadadb",
            text: "#3a1a20",
            label: "#6f1d2c",
            title: "#7a1f2e",
            accent: "#8c2a3a",
            h_fg: "#7a1f2e",
            heading: Heading::Line,
            frame: Frame::Corners("#8c2a3a", 1.0),
            emblem: Some((Motif::Lotus, "#7a1f2e", 20.0)),
            ..base
        },
        NavyGold => Design {
            paper: "#ffffff",
            desk: "#e6e8ee",
            text: "#1d2338",
            label: "#1f2a4a",
            title: "#1f2a4a",
            accent: "#c99a2e",
            h_fg: "#b8891e",
            heading: Heading::Caps,
            frame: Frame::NavyDiamonds("#1f2a4a", "#c99a2e"),
            emblem: Some((Motif::Solid, "#c99a2e", 22.0)),
            ..base
        },
        TurquoiseTile => Design {
            paper: "#fffdf4",
            desk: "#e8e6d8",
            text: "#222222",
            label: "#0e5a62",
            title: "#0e6b73",
            accent: "#e07a1f",
            h_fg: "#0e6b73",
            heading: Heading::Centre,
            frame: Frame::Tiles("#16a5a5", "#e8821c", "#f2c230"),
            emblem: Some((Motif::Seated, "#e07a1f", 22.0)),
            ..base
        },
        FestiveBanner => Design {
            paper: "#fff4d6",
            paper_style: Paper::Wash("#fffaea", "#fbe3a2"),
            desk: "#efe2bd",
            text: "#3a2512",
            label: "#9a3412",
            title: "#b45309",
            accent: "#e8a317",
            h_fg: "#ffffff",
            h_bg: "#c2410c",
            heading: Heading::Bar,
            frame: Frame::Diamond("#c2410c", "#e8a317"),
            emblem: Some((Motif::Banner, "#000", 48.0)),
            ..base
        },
        MarigoldGarland => Design {
            paper: "#fff7dc",
            paper_style: Paper::Wash("#fffbe9", "#fbe6a6"),
            desk: "#ede2bf",
            text: "#3b2a12",
            label: "#8a5a00",
            title: "#9a6700",
            accent: "#c39f52",
            h_fg: "#8a5a00",
            heading: Heading::Left,
            frame: Frame::Garland("#c39f52", "#d9b45a"),
            emblem: Some((Motif::Solid, "#d9822b", 22.0)),
            watermark: Some((Motif::Lotus, "#c39f52", 0.09, 140.0)),
            ..base
        },
        ClassicRed => Design {
            paper: "#ffffff",
            desk: "#eceaea",
            text: "#3a1010",
            label: "#b3121b",
            title: "#b3121b",
            accent: "#d9a3a3",
            h_fg: "#b3121b",
            heading: Heading::Line,
            frame: Frame::Thin("#b3121b"),
            watermark: Some((Motif::Turban, "#b3121b", 0.06, 140.0)),
            serif: true,
            ..base
        },
    }
}

/// One corner flourish, drawn for the top-left corner at the origin.
fn flourish(c: &str) -> String {
    format!(
        "<g fill='none' stroke='{c}' stroke-width='.55' stroke-linecap='round'>\
         <path d='M0 0H58M0 0V58' stroke-width='.7'/>\
         <path d='M3.5 3.5C3.5 19 9.5 30 23 32C29 33 32 28.500 29 25.500C27 23.500 24 25 25 27'/>\
         <path d='M3.5 3.5C19 3.500 30 9.500 32 23C33 29 28.500 32 25.500 29C23.500 27 25 24 27 25'/>\
         <path d='M8 8C14 9 18 13 19 19'/><path d='M8 8C9 14 13 18 19 19'/></g>\
         <g fill='{c}'><ellipse cx='13' cy='13' rx='6.500' ry='2.300' transform='rotate(45 13 13)' opacity='.55'/>\
         <circle cx='6.500' cy='6.500' r='1.300'/><circle cx='40' cy='3.500' r='.9'/><circle cx='3.500' cy='40' r='.9'/>\
         <circle cx='50' cy='3.500' r='.6'/><circle cx='3.500' cy='50' r='.6'/></g>"
    )
}

fn four_corners(inner: &str, inset: f32, scale: f32) -> String {
    let (a, b) = (inset, 210.0 - inset);
    let (c, d) = (inset, 297.0 - inset);
    format!(
        "<g transform='translate({a} {c}) scale({scale})'>{inner}</g>\
         <g transform='translate({b} {c}) scale({} {scale})'>{inner}</g>\
         <g transform='translate({a} {d}) scale({scale} {})'>{inner}</g>\
         <g transform='translate({b} {d}) scale({} {})'>{inner}</g>",
        -scale, -scale, -scale, -scale
    )
}

fn frame_svg(f: Frame) -> String {
    match f {
        Frame::None => String::new(),
        Frame::Thin(c) => format!(
            "<rect x='8' y='8' width='194' height='281' fill='none' stroke='{c}' stroke-width='.45'/>"
        ),
        Frame::ThinDouble(a, b) => format!(
            "<rect x='7' y='7' width='196' height='283' fill='none' stroke='{a}' stroke-width='.6'/>\
             <rect x='9' y='9' width='192' height='279' fill='none' stroke='{b}' stroke-width='.3'/>"
        ),
        Frame::Diamond(p, a) => format!(
            "<rect x='6' y='6' width='198' height='285' fill='none' stroke='{p}' stroke-width='.45'/>\
             <rect x='7.4' y='7.4' width='195.2' height='282.2' fill='none' stroke='{p}' stroke-width='.45'/>\
             <rect x='9.6' y='9.6' width='190.8' height='277.8' fill='none' stroke='{a}' stroke-width='.3'/>\
             <g fill='{a}'>\
             <rect x='-2' y='-2' width='4' height='4' transform='translate(6 6) rotate(45)'/>\
             <rect x='-2' y='-2' width='4' height='4' transform='translate(204 6) rotate(45)'/>\
             <rect x='-2' y='-2' width='4' height='4' transform='translate(6 291) rotate(45)'/>\
             <rect x='-2' y='-2' width='4' height='4' transform='translate(204 291) rotate(45)'/></g>"
        ),
        Frame::Corners(c, s) => format!(
            "<rect x='8' y='8' width='194' height='281' fill='none' stroke='{c}' stroke-width='.35' opacity='.7'/>{}",
            four_corners(&flourish(c), 8.0, s * 0.4)
        ),
        Frame::NavyDiamonds(n, g) => {
            let corner = format!(
                "<rect x='-5' y='-5' width='10' height='10' fill='none' stroke='{g}' stroke-width='.5' transform='translate(0 0) rotate(45)'/>\
                 <rect x='-3.200' y='-3.200' width='6.400' height='6.400' fill='{n}' transform='rotate(45)'/>\
                 <rect x='-6.500' y='-6.500' width='13' height='13' fill='none' stroke='{n}' stroke-width='.5' transform='rotate(45)'/>"
            );
            format!(
                "<rect x='9' y='9' width='192' height='279' fill='none' stroke='{n}' stroke-width='.4'/>\
                 <g fill='{g}'><circle cx='9' cy='60' r='.9'/><circle cx='9' cy='237' r='.9'/>\
                 <circle cx='201' cy='60' r='.9'/><circle cx='201' cy='237' r='.9'/></g>\
                 <g transform='translate(10 10)'>{corner}</g><g transform='translate(200 10)'>{corner}</g>\
                 <g transform='translate(10 287)'>{corner}</g><g transform='translate(200 287)'>{corner}</g>"
            )
        }
        Frame::Tiles(a, b, c) => format!(
            "<defs><pattern id='t' width='14' height='14' patternUnits='userSpaceOnUse'>\
             <rect width='7' height='7' fill='{a}'/><rect x='7' width='7' height='7' fill='#fffdf4'/>\
             <rect y='7' width='7' height='7' fill='#fffdf4'/><rect x='7' y='7' width='7' height='7' fill='{a}'/>\
             <path d='M3.500 1L6 3.500L3.500 6L1 3.500Z' fill='{b}'/><path d='M10.500 1L13 3.500L10.500 6L8 3.500Z' fill='{c}'/>\
             <path d='M3.500 8L6 10.500L3.500 13L1 10.500Z' fill='{c}'/><path d='M10.500 8L13 10.500L10.500 13L8 10.500Z' fill='{b}'/>\
             </pattern></defs>\
             <svg x='0' y='0' width='210' height='7'><rect width='210' height='7' fill='url(#t)'/></svg>\
             <svg x='0' y='290' width='210' height='7'><rect width='210' height='7' fill='url(#t)'/></svg>\
             <svg x='0' y='7' width='7' height='283'><rect width='7' height='283' fill='url(#t)'/></svg>\
             <svg x='203' y='7' width='7' height='283'><rect width='7' height='283' fill='url(#t)'/></svg>"
        ),
        Frame::Garland(c, r) => {
            let strands = assets::vector_parts(Motif::Garland)
                .map(|(w, _h, inner)| {
                    let k = 105.0 / w;
                    let g = assets::tinted(inner, c, 1.0).replace('"', "'");
                    format!(
                        "<g transform='scale({k})'>{g}</g><g transform='translate(105 0) scale({k})'>{g}</g>"
                    )
                })
                .unwrap_or_default();
            format!(
                "{strands}<rect x='8' y='8' width='194' height='281' fill='none' stroke='{r}' stroke-width='.4' opacity='.7'/>"
            )
        }
        Frame::Band(g) => format!(
            "<defs><pattern id='b' width='9' height='10' patternUnits='userSpaceOnUse'>\
             <path d='M0 0H9L4.500 7Z' fill='{g}'/><circle cx='4.500' cy='8.800' r='.9' fill='{g}'/></pattern></defs>\
             <svg x='0' y='0' width='210' height='10'><rect width='210' height='10' fill='url(#b)' opacity='.9'/></svg>\
             <svg x='0' y='287' width='210' height='10'><rect width='210' height='10' fill='url(#b)' opacity='.9' transform='translate(0 10) scale(1 -1)'/></svg>\
             <rect x='7' y='14' width='196' height='269' fill='none' stroke='{g}' stroke-width='.5'/>\
             <rect x='8.600' y='15.600' width='192.800' height='265.800' fill='none' stroke='{g}' stroke-width='.25'/>"
        ),
    }
}

fn paper_svg(d: &Design) -> String {
    match d.paper_style {
        Paper::Flat => format!("<rect width='210' height='297' fill='{}'/>", d.paper),
        Paper::Vignette(a, b) => format!(
            "<defs><radialGradient id='pv' cx='50%' cy='45%' r='75%'><stop offset='0' stop-color='{a}'/>\
             <stop offset='1' stop-color='{b}'/></radialGradient></defs>\
             <rect width='210' height='297' fill='url(#pv)'/>"
        ),
        Paper::Wash(a, b) => format!(
            "<defs><linearGradient id='pw' x1='0' y1='0' x2='1' y2='1'><stop offset='0' stop-color='{a}'/>\
             <stop offset='.55' stop-color='{}'/><stop offset='1' stop-color='{b}'/></linearGradient></defs>\
             <rect width='210' height='297' fill='url(#pw)'/>",
            d.paper
        ),
    }
}

fn watermark_svg(d: &Design) -> String {
    let Some((m, color, op, width)) = d.watermark else {
        return String::new();
    };
    let Some((w, h, inner)) = assets::vector_parts(m) else {
        return String::new();
    };
    let k = width / w;
    let (x, y) = ((210.0 - width) / 2.0, (297.0 - h * k) / 2.0 + 6.0);
    format!(
        "<g transform='translate({x} {y}) scale({k})'>{}</g>",
        assets::tinted(inner, color, op).replace('"', "'")
    )
}

/// CSS `url(...)` of the one-page decoration tile.
pub fn page_tile(d: &Design, artwork: bool) -> String {
    let wm = if artwork { watermark_svg(d) } else { String::new() };
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 210 297' preserveAspectRatio='none'>{}{}{}</svg>",
        paper_svg(d),
        wm,
        frame_svg(d.frame)
    );
    format!("url(\"{}\")", assets::svg_data_uri(&svg))
}
