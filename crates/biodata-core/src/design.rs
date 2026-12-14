//! Visual design of every template: colours, headings, page frame and artwork.
//! The page decoration is a single SVG tile exactly one A4 page tall, repeated
//! down the page, so the border and watermark appear on every printed page.

use crate::assets::{self, Motif};
use crate::model::{Art, ColorTheme, Settings, TemplateKind};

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
    /// Rule with a scalloped edge: (rule, scallop).
    Scallop(&'static str, &'static str),
    /// Double rule with a dotted inner line: (colour).
    Dots(&'static str),
    /// Thick–thin–thick triple rule: (outer, inner).
    Triple(&'static str, &'static str),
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
        RoyalPurple => Design {
            paper: "#3f1d63",
            paper_style: Paper::Vignette("#4e2678", "#2f1349"),
            desk: "#241230",
            text: "#fbf3ff",
            label: "#ecd28a",
            title: "#e7c35f",
            accent: "#c99a2e",
            h_fg: "#e7c35f",
            heading: Heading::Caps,
            frame: Frame::Band("#c99a2e"),
            watermark: Some((Motif::Lotus, "#e7c35f", 0.07, 140.0)),
            emblem: Some((Motif::Turban, "#e7c35f", 24.0)),
            serif: true,
            ..base
        },
        Sandalwood => Design {
            paper: "#f6ead3",
            paper_style: Paper::Wash("#fbf3e3", "#ecd9b4"),
            desk: "#e0d3b9",
            text: "#3a2a18",
            label: "#7a5326",
            title: "#8a5a22",
            accent: "#a9793a",
            h_fg: "#8a5a22",
            heading: Heading::Centre,
            frame: Frame::ThinDouble("#a9793a", "#caa56b"),
            watermark: Some((Motif::Seated, "#a9793a", 0.10, 120.0)),
            emblem: Some((Motif::Lotus, "#a9793a", 22.0)),
            serif: true,
            ..base
        },
        PeacockTeal => Design {
            paper: "#f3fbfa",
            paper_style: Paper::Wash("#fafefd", "#cfeae7"),
            desk: "#d6e6e4",
            text: "#17302f",
            label: "#0e5a62",
            title: "#0e6b73",
            accent: "#d98a1f",
            h_fg: "#ffffff",
            h_bg: "#0e6b73",
            heading: Heading::Bar,
            frame: Frame::ThinDouble("#0e6b73", "#d98a1f"),
            watermark: Some((Motif::Lotus, "#0e6b73", 0.08, 140.0)),
            emblem: Some((Motif::Solid, "#0e6b73", 22.0)),
            ..base
        },
        SunriseSaffron => Design {
            paper: "#fff1d6",
            paper_style: Paper::Wash("#fffaf0", "#fcd9a0"),
            desk: "#ecd9b5",
            text: "#3d2208",
            label: "#a2400a",
            title: "#b8470d",
            accent: "#e8730c",
            h_fg: "#a2400a",
            heading: Heading::Left,
            frame: Frame::Corners("#e8730c", 1.1),
            emblem: Some((Motif::Painting, "#000", 26.0)),
            ..base
        },
        KesariScallop => Design {
            paper: "#fff3d9",
            paper_style: Paper::Wash("#fffaf0", "#fbd9a0"),
            desk: "#ecd9b5",
            text: "#3d2208",
            label: "#9a3412",
            title: "#c2410c",
            accent: "#e8730c",
            h_fg: "#ffffff",
            h_bg: "#c2410c",
            heading: Heading::Bar,
            frame: Frame::Scallop("#e8a317", "#c2410c"),
            emblem: Some((Motif::Solid, "#c2410c", 22.0)),
            ..base
        },
        PearlDots => Design {
            paper: "#fdeef0",
            paper_style: Paper::Wash("#fff7f7", "#f5cdd4"),
            desk: "#ead8da",
            text: "#3a1a24",
            label: "#8c2a4a",
            title: "#a1305a",
            accent: "#c9962e",
            h_fg: "#a1305a",
            heading: Heading::Caps,
            frame: Frame::Dots("#a1305a"),
            watermark: Some((Motif::Seated, "#c9962e", 0.10, 120.0)),
            emblem: Some((Motif::Lotus, "#a1305a", 21.0)),
            serif: true,
            ..base
        },
        MidnightGold => Design {
            paper: "#14213d",
            paper_style: Paper::Vignette("#1b2d54", "#0d1630"),
            desk: "#0b1020",
            text: "#f4f1e6",
            label: "#e0b94e",
            title: "#e0b94e",
            accent: "#c99a2e",
            h_fg: "#e0b94e",
            heading: Heading::Caps,
            frame: Frame::Triple("#c99a2e", "#e0b94e"),
            watermark: Some((Motif::Solid, "#e0b94e", 0.06, 130.0)),
            emblem: Some((Motif::Line, "#e0b94e", 24.0)),
            serif: true,
            ..base
        },
        JadeScallop => Design {
            paper: "#f1faf3",
            paper_style: Paper::Wash("#f9fdf9", "#cfe9d6"),
            desk: "#d8e5da",
            text: "#16301f",
            label: "#14633f",
            title: "#14633f",
            accent: "#b8860b",
            h_fg: "#ffffff",
            h_bg: "#14633f",
            heading: Heading::Bar,
            frame: Frame::Scallop("#b8860b", "#14633f"),
            emblem: Some((Motif::Turban, "#14633f", 25.0)),
            ..base
        },
        MonoTriple => Design {
            paper: "#ffffff",
            desk: "#ecebea",
            text: "#222222",
            label: "#333333",
            title: "#222222",
            accent: "#888888",
            h_fg: "#222222",
            heading: Heading::Centre,
            frame: Frame::Triple("#222222", "#888888"),
            emblem: Some((Motif::Line, "#333333", 22.0)),
            serif: true,
            ..base
        },
        TempleArch => Design {
            paper: "#fbf3df",
            paper_style: Paper::Wash("#fffaf0", "#efdcb2"),
            desk: "#e3d6b8",
            text: "#35260f",
            label: "#7a1f2e",
            title: "#7a1f2e",
            accent: "#b8860b",
            h_fg: "#7a1f2e",
            heading: Heading::Centre,
            frame: Frame::Diamond("#7a1f2e", "#b8860b"),
            watermark: Some((Motif::Lotus, "#b8860b", 0.08, 140.0)),
            emblem: Some((Motif::Arch, "#7a1f2e", 30.0)),
            serif: true,
            ..base
        },
        PetalBlush => Design {
            paper: "#fff3f1",
            paper_style: Paper::Wash("#fffaf9", "#f9cfcc"),
            desk: "#ecd9d6",
            text: "#3b1c22",
            label: "#a62d56",
            title: "#a62d56",
            accent: "#c9962e",
            h_fg: "#a62d56",
            heading: Heading::Caps,
            frame: Frame::Corners("#a62d56", 1.0),
            emblem: Some((Motif::Petals, "#a62d56", 27.0)),
            ..base
        },
        RoyalMedallion => Design {
            paper: "#0b3d26",
            paper_style: Paper::Vignette("#0f5132", "#072a1a"),
            desk: "#04180f",
            text: "#f6f3e4",
            label: "#e6c565",
            title: "#e6c565",
            accent: "#c9a227",
            h_fg: "#e6c565",
            heading: Heading::Caps,
            frame: Frame::ThinDouble("#e6c565", "#c9a227"),
            watermark: Some((Motif::Medallion, "#e6c565", 0.06, 130.0)),
            emblem: Some((Motif::Medallion, "#e6c565", 27.0)),
            serif: true,
            ..base
        },
        GaneshaDawn => Design {
            paper: "#fff3dc",
            paper_style: Paper::Wash("#fffaf0", "#fbd7a0"),
            desk: "#ecd9b5",
            text: "#3d2208",
            label: "#a2400a",
            title: "#b8470d",
            accent: "#e8730c",
            h_fg: "#a2400a",
            heading: Heading::Centre,
            frame: Frame::Corners("#e8730c", 1.1),
            watermark: Some((Motif::Decor(crate::ornaments::Decor::DawnSun), "#c2410c", 0.2, 150.0)),
            ..base
        },
        GaneshaTemple => Design {
            paper: "#fbf3df",
            paper_style: Paper::Wash("#fffaf0", "#efdcb2"),
            desk: "#e3d6b8",
            text: "#35260f",
            label: "#7a1f2e",
            title: "#7a1f2e",
            accent: "#b8860b",
            h_fg: "#7a1f2e",
            heading: Heading::Centre,
            frame: Frame::Diamond("#7a1f2e", "#b8860b"),
            watermark: Some((Motif::Decor(crate::ornaments::Decor::TempleGateway), "#7a1f2e", 0.17, 150.0)),
            serif: true,
            ..base
        },
        GaneshaMidnight => Design {
            paper: "#0d1b3a",
            paper_style: Paper::Vignette("#14264f", "#08122a"),
            desk: "#050b1c",
            text: "#f4efe0",
            label: "#e6c565",
            title: "#e6c565",
            accent: "#c9a227",
            h_fg: "#e6c565",
            heading: Heading::Caps,
            frame: Frame::ThinDouble("#e6c565", "#c9a227"),
            watermark: Some((Motif::Decor(crate::ornaments::Decor::Rosette), "#e6c565", 0.16, 150.0)),
            serif: true,
            ..base
        },
        GaneshaLotus => Design {
            paper: "#fff3f1",
            paper_style: Paper::Wash("#fffaf9", "#f9cfcc"),
            desk: "#ecd9d6",
            text: "#3b1c22",
            label: "#a62d56",
            title: "#a62d56",
            accent: "#c9962e",
            h_fg: "#a62d56",
            heading: Heading::Caps,
            frame: Frame::Corners("#a62d56", 1.0),
            watermark: Some((Motif::Decor(crate::ornaments::Decor::LotusBuds), "#a62d56", 0.18, 150.0)),
            ..base
        },
        GaneshaEmerald => Design {
            paper: "#0b3d26",
            paper_style: Paper::Vignette("#0f5132", "#072a1a"),
            desk: "#04180f",
            text: "#f6f3e4",
            label: "#e6c565",
            title: "#e6c565",
            accent: "#c9a227",
            h_fg: "#e6c565",
            heading: Heading::Caps,
            frame: Frame::Triple("#e6c565", "#c9a227"),
            watermark: Some((Motif::Seated, "#e6c565", 0.16, 150.0)),
            serif: true,
            ..base
        },
        GaneshaIvory => Design {
            paper: "#fffaf0",
            desk: "#ece4d2",
            text: "#2b2112",
            label: "#8a5a00",
            title: "#8a5a00",
            accent: "#b8860b",
            h_fg: "#8a5a00",
            heading: Heading::Centre,
            frame: Frame::ThinDouble("#b8860b", "#d9b44a"),
            watermark: Some((Motif::Line, "#8a5a00", 0.18, 150.0)),
            serif: true,
            ..base
        },
        ShubhLabh => Design {
            paper: "#fff6e6",
            paper_style: Paper::Wash("#fffcf5", "#fde3b4"),
            desk: "#ecdcb9",
            text: "#3d2208",
            label: "#b8470d",
            title: "#c2410c",
            accent: "#e8730c",
            h_fg: "#ffffff",
            h_bg: "#c2410c",
            heading: Heading::Bar,
            frame: Frame::Dots("#c2410c"),
            emblem: Some((Motif::Flanked, "#c2410c", 20.0)),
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
                    let g = assets::tinted(&inner, c, 1.0).replace('"', "'");
                    format!(
                        "<g transform='scale({k})'>{g}</g><g transform='translate(105 0) scale({k})'>{g}</g>"
                    )
                })
                .unwrap_or_default();
            format!(
                "{strands}<rect x='8' y='8' width='194' height='281' fill='none' stroke='{r}' stroke-width='.4' opacity='.7'/>"
            )
        }
        Frame::Scallop(rule, sc) => {
            let (x0, x1, y0, y1) = (10.0f32, 200.0f32, 10.0f32, 287.0f32);
            let nx = 38.0f32;
            let ny = 55.0f32;
            let (sx, sy) = ((x1 - x0) / nx, (y1 - y0) / ny);
            let (rx, ry) = (sx / 2.0, sy / 2.0);
            let mut d = String::new();
            d.push_str(&format!("M{x0} {y0}"));
            for _ in 0..nx as i32 { d.push_str(&format!("a{rx} {rx} 0 0 0 {sx} 0")); }
            for _ in 0..ny as i32 { d.push_str(&format!("a{ry} {ry} 0 0 0 0 {sy}")); }
            for _ in 0..nx as i32 { d.push_str(&format!("a{rx} {rx} 0 0 0 {} 0", -sx)); }
            for _ in 0..ny as i32 { d.push_str(&format!("a{ry} {ry} 0 0 0 0 {}", -sy)); }
            d.push('Z');
            format!(
                "<rect x='15' y='15' width='180' height='267' fill='none' stroke='{rule}' stroke-width='.45'/>\
                 <path d='{d}' fill='none' stroke='{sc}' stroke-width='.5'/>"
            )
        }
        Frame::Dots(c) => format!(
            "<rect x='7' y='7' width='196' height='283' fill='none' stroke='{c}' stroke-width='.5'/>\
             <rect x='10' y='10' width='190' height='277' fill='none' stroke='{c}' stroke-width='1.1' \
             stroke-linecap='round' stroke-dasharray='0.1 2.4'/>\
             <rect x='13' y='13' width='184' height='271' fill='none' stroke='{c}' stroke-width='.3'/>"
        ),
        Frame::Triple(a, b) => format!(
            "<rect x='6' y='6' width='198' height='285' fill='none' stroke='{a}' stroke-width='1.2'/>\
             <rect x='8.4' y='8.4' width='193.2' height='280.2' fill='none' stroke='{b}' stroke-width='.3'/>\
             <rect x='10' y='10' width='190' height='277' fill='none' stroke='{a}' stroke-width='.6'/>"
        ),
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
        assets::tinted(&inner, color, op).replace('"', "'")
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

struct Palette {
    deep: &'static str,
    accent: &'static str,
    lt_paper: &'static str,
    lt_a: &'static str,
    lt_b: &'static str,
    dk_paper: &'static str,
    dk_a: &'static str,
    dk_b: &'static str,
    dk_light: &'static str,
}

fn palette(t: ColorTheme) -> Option<Palette> {
    let p = |deep, accent, lt_paper, lt_a, lt_b, dk_paper, dk_a, dk_b, dk_light| {
        Some(Palette { deep, accent, lt_paper, lt_a, lt_b, dk_paper, dk_a, dk_b, dk_light })
    };
    match t {
        ColorTheme::Original => None,
        ColorTheme::Maroon => p("#7a1f2e", "#c99a2e", "#fff6f2", "#fffaf7", "#f3d3d0", "#5f1325", "#701a2e", "#4e0e1d", "#f2b45a"),
        ColorTheme::Saffron => p("#c2410c", "#f59e0b", "#fff6e3", "#fffaf0", "#fde1b0", "#7c2d12", "#92400e", "#5f2209", "#fcd34d"),
        ColorTheme::Emerald => p("#0f5132", "#b8860b", "#f6faf0", "#fbfdf6", "#d6e8cf", "#0b3d26", "#0f5132", "#072a1a", "#e6c565"),
        ColorTheme::RoyalBlue => p("#1f2a4a", "#c99a2e", "#f7f9ff", "#ffffff", "#d6def3", "#14213d", "#1b2d54", "#0d1630", "#e0b94e"),
        ColorTheme::Rose => p("#9d3050", "#d4a24c", "#fff1f2", "#fff7f7", "#f6c6cf", "#6b1a35", "#7d2342", "#52122a", "#f5c28a"),
        ColorTheme::Purple => p("#5b2a86", "#c99a2e", "#f8f2fc", "#fcf8ff", "#e2d0f2", "#3f1d63", "#4e2678", "#2f1349", "#e7c35f"),
        ColorTheme::Teal => p("#0e6b73", "#e07a1f", "#f0fafa", "#f8fdfd", "#c5e6e6", "#08454b", "#0c565d", "#05343a", "#f0b36a"),
        ColorTheme::Charcoal => p("#2b2b2b", "#9a7b2f", "#fafafa", "#ffffff", "#e4e4e4", "#1e1e24", "#2a2a33", "#15151a", "#d9b85c"),
    }
}

/// Perceived brightness 0..1 of `#rrggbb`.
fn luminance(hex: &str) -> f32 {
    let h = hex.trim_start_matches('#');
    if h.len() != 6 {
        return 1.0;
    }
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap_or(255) as f32 / 255.0;
    0.299 * c(0) + 0.587 * c(2) + 0.114 * c(4)
}

fn apply_theme(mut d: Design, t: ColorTheme) -> Design {
    let Some(p) = palette(t) else { return d };
    let dark = luminance(d.paper) < 0.35;
    if dark {
        d.paper = p.dk_paper;
        d.paper_style = Paper::Vignette(p.dk_a, p.dk_b);
        d.label = p.dk_light;
        d.title = p.dk_light;
        d.h_fg = p.dk_light;
        d.accent = p.accent;
        d.frame = Frame::Band(p.accent);
    } else {
        let washed = !matches!(d.paper_style, Paper::Flat) || d.paper != "#ffffff";
        d.paper = p.lt_paper;
        d.paper_style = if washed { Paper::Wash(p.lt_a, p.lt_b) } else { Paper::Flat };
        if washed {
            d.paper = p.lt_paper;
        }
        d.label = p.deep;
        d.title = p.deep;
        d.accent = p.accent;
        if d.h_bg != "transparent" {
            d.h_bg = p.deep;
            d.h_fg = "#ffffff";
        } else {
            d.h_fg = p.deep;
        }
        d.frame = match d.frame {
            Frame::None => Frame::None,
            Frame::Thin(_) => Frame::Thin(p.deep),
            Frame::ThinDouble(..) => Frame::ThinDouble(p.deep, p.accent),
            Frame::Diamond(..) => Frame::Diamond(p.deep, p.accent),
            Frame::Corners(_, s) => Frame::Corners(p.deep, s),
            Frame::NavyDiamonds(..) => Frame::NavyDiamonds(p.deep, p.accent),
            Frame::Tiles(..) => Frame::Tiles(p.deep, p.accent, p.dk_light),
            Frame::Band(_) => Frame::Band(p.accent),
            Frame::Garland(..) => Frame::Garland(p.accent, p.dk_light),
            Frame::Scallop(..) => Frame::Scallop(p.deep, p.accent),
            Frame::Dots(_) => Frame::Dots(p.deep),
            Frame::Triple(..) => Frame::Triple(p.deep, p.accent),
        };
    }
    let tint = if dark { p.dk_light } else { p.deep };
    if let Some((m, c, h)) = d.emblem {
        if c != "#000" {
            d.emblem = Some((m, tint, h));
        }
    }
    if let Some((m, _, o, w)) = d.watermark {
        d.watermark = Some((m, if dark { p.dk_light } else { p.accent }, o, w));
    }
    d
}

fn art_motif(a: Art) -> Option<Motif> {
    match a {
        Art::Template | Art::None => None,
        Art::Solid => Some(Motif::Solid),
        Art::Line => Some(Motif::Line),
        Art::Lotus => Some(Motif::Lotus),
        Art::Turban => Some(Motif::Turban),
        Art::Seated => Some(Motif::Seated),
        Art::Painting => Some(Motif::Painting),
        Art::Leaf => Some(Motif::Leaf),
        Art::Medallion => Some(Motif::Medallion),
        Art::Arch => Some(Motif::Arch),
        Art::Petals => Some(Motif::Petals),
        Art::Flanked => Some(Motif::Flanked),
        Art::Rays => Some(Motif::Rays),
        Art::Mandala => Some(Motif::Mandala),
        Art::Halo => Some(Motif::Halo),
        Art::Shrine => Some(Motif::Shrine),
        Art::Decor(x) => Some(Motif::Decor(x)),
        Art::Gen(i) => Some(Motif::Gen(i)),
        Art::Tint(i) => Some(Motif::GenTint(i)),
    }
}

/// The template's design with the user's colour theme and Ganesha choices applied.
pub fn resolve(s: &Settings) -> Design {
    let mut d = apply_theme(design(s.template), s.theme);
    let dark = luminance(d.paper) < 0.35;
    let ink = if dark || luminance(d.title) < 0.6 { d.title } else { d.accent };
    match s.emblem_art {
        Art::Template => {}
        Art::None => d.emblem = None,
        a => {
            if let Some(m) = art_motif(a) {
                let h = match m {
                    Motif::Leaf => 28.0,
                    Motif::Painting => 26.0,
                    Motif::Seated => 20.0,
                    Motif::Arch => 30.0,
                    Motif::Flanked => 20.0,
                    Motif::Medallion | Motif::Petals | Motif::Rays | Motif::Mandala | Motif::Halo => 27.0,
                    Motif::Shrine => 30.0,
                    Motif::Decor(x) => x.height(),
                    Motif::Gen(i) | Motif::GenTint(i) => crate::ornaments::gen_height(i),
                    _ => 24.0,
                };
                let col = match (s.emblem_tint, a) {
                    (Some(t), _) => crate::ornaments::palette(t).1,
                    (None, Art::Tint(i)) => crate::ornaments::tint_hex(i),
                    _ => ink,
                };
                d.emblem = Some((m, col, h));
            }
        }
    }
    match s.watermark_art {
        Art::Template => {}
        Art::None => d.watermark = None,
        a if a.is_vector() => {
            if let Some(m) = art_motif(a) {
                let col = match (s.watermark_tint, a) {
                    (Some(t), _) => crate::ornaments::palette(t).1,
                    (None, Art::Tint(i)) => crate::ornaments::tint_hex(i),
                    _ => if dark { d.title } else { d.accent },
                };
                d.watermark = Some((m, col, 0.09, 135.0));
            }
        }
        _ => {}
    }
    d
}

/// Preview image (data URI) of a Ganesha artwork, tinted for a light page.
pub fn art_preview_uri(a: Art) -> Option<String> {
    let col = if let Art::Tint(i) = a { crate::ornaments::tint_hex(i) } else { "#7a1f2e" };
    art_motif(a).map(|m| assets::emblem_uri(m, col))
}
