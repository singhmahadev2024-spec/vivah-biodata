//! Twenty decorated Ganesha emblems. Each places one of the supplied Ganesha drawings inside an
//! ornament drawn here from simple shapes (rings, rays, diyas, leaves, arches…). Everything is a
//! single-colour vector, so it can be tinted by any colour theme and used as emblem or watermark.

use crate::assets::{nest, Motif};
use serde::{Deserialize, Serialize};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decor {
    SunBurst,
    ScallopCrest,
    DiamondFrame,
    OvalBeads,
    SquareFrame,
    TwinDiyas,
    LotusBuds,
    Torana,
    Hexagon,
    CuspedArch,
    TempleGateway,
    Rosette,
    BeadGarland,
    VineLeaves,
    StarRing,
    RangoliDiamond,
    Shield,
    AuspiciousRing,
    DawnSun,
    FloralWreath,
}

impl Decor {
    pub const ALL: [Decor; 20] = [
        Decor::SunBurst,
        Decor::ScallopCrest,
        Decor::DiamondFrame,
        Decor::OvalBeads,
        Decor::SquareFrame,
        Decor::TwinDiyas,
        Decor::LotusBuds,
        Decor::Torana,
        Decor::Hexagon,
        Decor::CuspedArch,
        Decor::TempleGateway,
        Decor::Rosette,
        Decor::BeadGarland,
        Decor::VineLeaves,
        Decor::StarRing,
        Decor::RangoliDiamond,
        Decor::Shield,
        Decor::AuspiciousRing,
        Decor::DawnSun,
        Decor::FloralWreath,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Decor::SunBurst => "Sun burst",
            Decor::ScallopCrest => "Scallop crest",
            Decor::DiamondFrame => "Diamond frame",
            Decor::OvalBeads => "Beaded oval",
            Decor::SquareFrame => "Square frame",
            Decor::TwinDiyas => "Twin diyas",
            Decor::LotusBuds => "Lotus buds",
            Decor::Torana => "Torana",
            Decor::Hexagon => "Hexagon",
            Decor::CuspedArch => "Cusped arch",
            Decor::TempleGateway => "Temple gateway",
            Decor::Rosette => "Rosette",
            Decor::BeadGarland => "Bead garland",
            Decor::VineLeaves => "Vine & leaves",
            Decor::StarRing => "Star ring",
            Decor::RangoliDiamond => "Rangoli diamond",
            Decor::Shield => "Crest",
            Decor::AuspiciousRing => "Shubh ring",
            Decor::DawnSun => "Dawn sun",
            Decor::FloralWreath => "Floral wreath",
        }
    }

    /// Printed height (mm) when used as the page-top emblem.
    pub fn height(self) -> f32 {
        match self {
            Decor::OvalBeads | Decor::DawnSun => 24.0,
            Decor::TwinDiyas | Decor::LotusBuds | Decor::VineLeaves => 25.0,
            Decor::TempleGateway | Decor::Torana | Decor::BeadGarland => 28.0,
            Decor::CuspedArch | Decor::Shield | Decor::AuspiciousRing => 30.0,
            _ => 27.0,
        }
    }
}

type Canvas = (f32, f32, String);

fn f(v: f32) -> String {
    let s = format!("{v:.1}");
    s.strip_suffix(".0").map(str::to_string).unwrap_or(s)
}

/// Even-odd ring (circle band).
fn ring(cx: f32, cy: f32, ro: f32, ri: f32) -> String {
    format!(
        "<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M{} {}a{ro} {ro} 0 1 0 {} 0a{ro} {ro} 0 1 0 {} 0ZM{} {}a{ri} {ri} 0 1 0 {} 0a{ri} {ri} 0 1 0 {} 0Z\"/>",
        f(cx - ro), f(cy), f(2.0 * ro), f(-2.0 * ro), f(cx - ri), f(cy), f(2.0 * ri), f(-2.0 * ri)
    )
}

fn dot(x: f32, y: f32, r: f32) -> String {
    format!("<circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#000\"/>", f(x), f(y), f(r))
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> String {
    format!("<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#000\"/>", f(x), f(y), f(w), f(h))
}

/// Pointed leaf / petal rooted at (x,y), pointing up, rotated by `deg` clockwise.
fn leaf(x: f32, y: f32, len: f32, wid: f32, deg: f32) -> String {
    format!(
        "<path fill=\"#000\" transform=\"translate({} {}) rotate({})\" d=\"M0 0c{w} {a} {w} {b} 0 {l}c-{w} {c} -{w} {d} 0 {e}Z\"/>",
        f(x),
        f(y),
        f(deg),
        w = f(wid),
        a = f(-len * 0.3),
        b = f(-len * 0.7),
        l = f(-len),
        c = f(len * 0.3),
        d = f(len * 0.7),
        e = f(len),
    )
}

/// Polygon outline band: even-odd between two point lists.
fn band(outer: &[(f32, f32)], inner: &[(f32, f32)]) -> String {
    let p = |pts: &[(f32, f32)]| {
        let mut s = String::new();
        for (i, (x, y)) in pts.iter().enumerate() {
            s.push_str(&format!("{}{} {}", if i == 0 { "M" } else { "L" }, f(*x), f(*y)));
        }
        s.push('Z');
        s
    };
    format!("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"{}{}\"/>", p(outer), p(inner))
}

fn regular(cx: f32, cy: f32, r: f32, n: usize, rot: f32) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = rot + i as f32 * TAU / n as f32;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn star(cx: f32, cy: f32, ro: f32, ri: f32, n: usize) -> String {
    let mut d = String::new();
    for i in 0..n * 2 {
        let r = if i % 2 == 0 { ro } else { ri };
        let a = -PI / 2.0 + i as f32 * PI / n as f32;
        d.push_str(&format!("{}{} {}", if i == 0 { "M" } else { "L" }, f(cx + r * a.cos()), f(cy + r * a.sin())));
    }
    format!("<path fill=\"#000\" d=\"{d}Z\"/>")
}

fn diya(x: f32, y: f32, w: f32) -> String {
    let h = w * 0.36;
    format!(
        "<path fill=\"#000\" d=\"M{} {}h{}a{} {} 0 0 1 {} 0Z\"/>\
         <path fill=\"#000\" d=\"M{} {}c{} {} {} {} 0 {}c{} {} {} {} 0 {}Z\"/>{}",
        f(x), f(y), f(w), f(w / 2.0), f(h), f(-w),
        f(x + w / 2.0), f(y - w * 0.12),
        f(w * 0.2), f(-w * 0.25), f(w * 0.28), f(-w * 0.5), f(-w * 0.62),
        f(-w * 0.28), f(w * 0.12), f(-w * 0.2), f(w * 0.37), f(w * 0.62),
        rect(x + w * 0.2, y + h + w * 0.05, w * 0.6, w * 0.07)
    )
}

fn swastika(x: f32, y: f32, k: f32) -> String {
    [
        rect(x + 10.0 * k, y + 45.0 * k, 80.0 * k, 10.0 * k),
        rect(x + 45.0 * k, y + 10.0 * k, 10.0 * k, 80.0 * k),
        rect(x + 50.0 * k, y + 10.0 * k, 40.0 * k, 10.0 * k),
        rect(x + 80.0 * k, y + 50.0 * k, 10.0 * k, 40.0 * k),
        rect(x + 10.0 * k, y + 80.0 * k, 40.0 * k, 10.0 * k),
        rect(x + 10.0 * k, y + 10.0 * k, 10.0 * k, 40.0 * k),
    ]
    .concat()
}

pub fn build(d: Decor) -> Canvas {
    let mut g = String::from("<g>");
    let (w, h) = match d {
        Decor::SunBurst => {
            for i in 0..28 {
                let a = i as f32 * 360.0 / 28.0;
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({} 350 350)\" d=\"M350 8L364 100L336 100Z\"/>",
                    f(a)
                ));
            }
            g.push_str(&ring(350.0, 350.0, 244.0, 236.0));
            g.push_str(&nest(Motif::Solid, 140.0, 140.0, 420.0, 420.0));
            (700.0, 700.0)
        }
        Decor::ScallopCrest => {
            for i in 0..36 {
                let a = i as f32 * TAU / 36.0;
                g.push_str(&ring(350.0 + 316.0 * a.cos(), 350.0 + 316.0 * a.sin(), 28.0, 22.0));
            }
            g.push_str(&ring(350.0, 350.0, 292.0, 286.0));
            g.push_str(&nest(Motif::Lotus, 110.0, 110.0, 480.0, 480.0));
            (700.0, 700.0)
        }
        Decor::DiamondFrame => {
            let o = [(350.0, 6.0), (694.0, 350.0), (350.0, 694.0), (6.0, 350.0)];
            let i = [(350.0, 34.0), (666.0, 350.0), (350.0, 666.0), (34.0, 350.0)];
            let o2 = [(350.0, 50.0), (650.0, 350.0), (350.0, 650.0), (50.0, 350.0)];
            let i2 = [(350.0, 54.0), (646.0, 350.0), (350.0, 646.0), (54.0, 350.0)];
            g.push_str(&band(&o, &i));
            g.push_str(&band(&o2, &i2));
            for (x, y) in o {
                g.push_str(&dot(x, y, 14.0));
            }
            g.push_str(&nest(Motif::Seated, 160.0, 160.0, 380.0, 380.0));
            (700.0, 700.0)
        }
        Decor::OvalBeads => {
            let (cx, cy, rx, ry) = (380.0, 300.0, 350.0, 270.0);
            for i in 0..48 {
                let a = i as f32 * TAU / 48.0;
                g.push_str(&dot(cx + rx * a.cos(), cy + ry * a.sin(), 7.5));
            }
            g.push_str(&format!(
                "<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M{} {}a322 242 0 1 0 644 0a322 242 0 1 0 -644 0ZM{} {}a312 232 0 1 0 624 0a312 232 0 1 0 -624 0Z\"/>",
                f(cx - 322.0), f(cy), f(cx - 312.0), f(cy)
            ));
            g.push_str(&nest(Motif::Turban, 170.0, 40.0, 420.0, 520.0));
            (760.0, 600.0)
        }
        Decor::SquareFrame => {
            let o = [(10.0, 10.0), (690.0, 10.0), (690.0, 690.0), (10.0, 690.0)];
            let i = [(26.0, 26.0), (674.0, 26.0), (674.0, 674.0), (26.0, 674.0)];
            let o2 = [(40.0, 40.0), (660.0, 40.0), (660.0, 660.0), (40.0, 660.0)];
            let i2 = [(44.0, 44.0), (656.0, 44.0), (656.0, 656.0), (44.0, 656.0)];
            g.push_str(&band(&o, &i));
            g.push_str(&band(&o2, &i2));
            for (x, y) in o {
                g.push_str(&format!(
                    "<rect x=\"-26\" y=\"-26\" width=\"52\" height=\"52\" fill=\"#000\" transform=\"translate({} {}) rotate(45)\"/>",
                    f(x),
                    f(y)
                ));
            }
            g.push_str(&nest(Motif::Line, 100.0, 100.0, 500.0, 500.0));
            (700.0, 700.0)
        }
        Decor::TwinDiyas => {
            g.push_str(&nest(Motif::Solid, 250.0, 0.0, 400.0, 520.0));
            for x in [30.0, 735.0] {
                g.push_str(&diya(x, 400.0, 135.0));
                g.push_str(&diya(x + 15.0, 250.0, 105.0));
            }
            (900.0, 560.0)
        }
        Decor::LotusBuds => {
            g.push_str(&nest(Motif::Line, 250.0, 0.0, 400.0, 520.0));
            for bx in [140.0, 760.0] {
                for a in [-28.0, 0.0, 28.0] {
                    let len = if a == 0.0 { 190.0 } else { 140.0 };
                    g.push_str(&leaf(bx, 500.0, len, 32.0, a));
                }
                g.push_str(&rect(bx - 4.0, 490.0, 8.0, 40.0));
                g.push_str(&rect(bx - 70.0, 524.0, 140.0, 8.0));
            }
            (900.0, 560.0)
        }
        Decor::Torana => {
            g.push_str(&rect(40.0, 20.0, 720.0, 16.0));
            g.push_str(&rect(40.0, 20.0, 16.0, 220.0));
            g.push_str(&rect(744.0, 20.0, 16.0, 220.0));
            for i in 0..14 {
                let x = 80.0 + i as f32 * 51.0;
                g.push_str(&leaf(x + 18.0, 36.0, 78.0, 18.0, 180.0));
                g.push_str(&dot(x + 18.0, 140.0, 6.0));
            }
            g.push_str(&nest(Motif::Lotus, 190.0, 150.0, 420.0, 540.0));
            (800.0, 700.0)
        }
        Decor::Hexagon => {
            g.push_str(&band(&regular(350.0, 350.0, 345.0, 6, 0.0), &regular(350.0, 350.0, 322.0, 6, 0.0)));
            g.push_str(&band(&regular(350.0, 350.0, 300.0, 6, 0.0), &regular(350.0, 350.0, 294.0, 6, 0.0)));
            for (x, y) in regular(350.0, 350.0, 345.0, 6, 0.0) {
                g.push_str(&dot(x, y, 13.0));
            }
            g.push_str(&nest(Motif::Solid, 130.0, 130.0, 440.0, 440.0));
            (700.0, 700.0)
        }
        Decor::CuspedArch => {
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M40 760V330C40 160 250 120 320 24C390 120 600 160 600 330V760ZM60 740V330C60 175 258 138 320 58C382 138 580 175 580 330V740Z\"/>");
            g.push_str(&dot(320.0, 12.0, 14.0));
            g.push_str(&rect(30.0, 748.0, 580.0, 12.0));
            for x in [150.0, 490.0] {
                g.push_str(&dot(x, 150.0, 9.0));
            }
            g.push_str(&nest(Motif::Seated, 110.0, 190.0, 420.0, 520.0));
            (640.0, 770.0)
        }
        Decor::TempleGateway => {
            for x in [50.0, 790.0] {
                g.push_str(&rect(x + 10.0, 380.0, 60.0, 320.0));
                g.push_str(&rect(x, 360.0, 80.0, 26.0));
                g.push_str(&rect(x, 696.0, 80.0, 26.0));
            }
            g.push_str("<path fill=\"#000\" d=\"M80 380a370 370 0 0 1 740 0h-26a344 344 0 0 0 -688 0Z\"/>");
            g.push_str("<path fill=\"#000\" d=\"M140 380a310 310 0 0 1 620 0h-12a298 298 0 0 0 -596 0Z\"/>");
            g.push_str(&nest(Motif::Lotus, 210.0, 100.0, 480.0, 600.0));
            (900.0, 730.0)
        }
        Decor::Rosette => {
            for i in 0..12 {
                let a = i as f32 * 30.0;
                let r = a.to_radians();
                g.push_str(&leaf(350.0 + 214.0 * r.sin(), 350.0 - 214.0 * r.cos(), 132.0, 46.0, a));
                let a2 = a + 15.0;
                let r2 = a2.to_radians();
                g.push_str(&leaf(350.0 + 214.0 * r2.sin(), 350.0 - 214.0 * r2.cos(), 92.0, 26.0, a2));
            }
            g.push_str(&ring(350.0, 350.0, 214.0, 206.0));
            for i in 0..36 {
                let a = i as f32 * TAU / 36.0;
                g.push_str(&dot(350.0 + 190.0 * a.cos(), 350.0 + 190.0 * a.sin(), 4.0));
            }
            g.push_str(&nest(Motif::Solid, 160.0, 160.0, 380.0, 380.0));
            (700.0, 700.0)
        }
        Decor::BeadGarland => {
            g.push_str(&nest(Motif::Line, 130.0, 0.0, 500.0, 540.0));
            for i in 0..=24 {
                let t = i as f32 / 24.0;
                let x = 40.0 + t * 680.0;
                let y = 500.0 + 150.0 * (1.0 - (2.0 * t - 1.0).powi(2));
                g.push_str(&dot(x, y, if i % 6 == 0 { 13.0 } else { 8.5 }));
            }
            g.push_str(&leaf(380.0, 665.0, 70.0, 22.0, 180.0));
            (760.0, 740.0)
        }
        Decor::VineLeaves => {
            g.push_str(&nest(Motif::Turban, 250.0, 0.0, 400.0, 560.0));
            for (sx, dir) in [(150.0f32, 1.0f32), (750.0, -1.0)] {
                for i in 0..6 {
                    let y = 500.0 - i as f32 * 85.0;
                    let x = sx + dir * 22.0 * (i as f32 * 1.3).sin();
                    g.push_str(&dot(x, y, 5.0));
                    g.push_str(&leaf(x, y, 78.0, 24.0, dir * 55.0));
                    g.push_str(&leaf(x, y - 36.0, 66.0, 20.0, -dir * 55.0));
                }
                g.push_str(&rect(sx - 3.0, 60.0, 6.0, 470.0));
            }
            (900.0, 560.0)
        }
        Decor::StarRing => {
            g.push_str(&ring(350.0, 350.0, 340.0, 332.0));
            g.push_str(&ring(350.0, 350.0, 250.0, 244.0));
            for i in 0..8 {
                let a = i as f32 * TAU / 8.0;
                g.push_str(&star(350.0 + 292.0 * a.cos(), 350.0 + 292.0 * a.sin(), 36.0, 14.0, 8));
            }
            g.push_str(&nest(Motif::Seated, 130.0, 130.0, 440.0, 440.0));
            (700.0, 700.0)
        }
        Decor::RangoliDiamond => {
            for i in -6i32..=6 {
                for j in -6i32..=6 {
                    let m = i.abs() + j.abs();
                    if m == 6 || (m == 4 && (i + j) % 2 == 0 && i.abs() != j.abs()) {
                        g.push_str(&dot(350.0 + i as f32 * 54.0, 350.0 + j as f32 * 54.0, if m == 6 { 10.0 } else { 6.0 }));
                    }
                }
            }
            g.push_str(&nest(Motif::Lotus, 140.0, 140.0, 420.0, 420.0));
            (700.0, 700.0)
        }
        Decor::Shield => {
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M30 40H610V420C610 600 410 700 320 750C230 700 30 600 30 420ZM48 58V420C48 585 232 678 320 726C408 678 592 585 592 420V58Z\"/>");
            g.push_str("<path fill=\"#000\" fill-rule=\"evenodd\" d=\"M66 76H574V418C574 570 400 656 320 700C240 656 66 570 66 418ZM70 80V418C70 566 246 650 320 692C394 650 570 566 570 418V80Z\"/>");
            for x in [200.0, 320.0, 440.0] {
                g.push_str(&dot(x, 20.0, 12.0));
            }
            g.push_str(&nest(Motif::Solid, 100.0, 110.0, 440.0, 520.0));
            (640.0, 760.0)
        }
        Decor::AuspiciousRing => {
            g.push_str(&ring(350.0, 440.0, 330.0, 316.0));
            g.push_str(&ring(350.0, 440.0, 300.0, 296.0));
            g.push_str(&swastika(300.0, 0.0, 1.0));
            g.push_str(&dot(210.0, 50.0, 8.0));
            g.push_str(&dot(490.0, 50.0, 8.0));
            g.push_str(&nest(Motif::Line, 140.0, 230.0, 420.0, 420.0));
            (700.0, 780.0)
        }
        Decor::DawnSun => {
            for i in 0..15 {
                let a = -84.0 + i as f32 * 12.0;
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"rotate({} 400 520)\" d=\"M400 160L411 245L389 245Z\"/>",
                    f(a)
                ));
            }
            g.push_str("<path fill=\"#000\" d=\"M120 520a280 280 0 0 1 560 0h-14a266 266 0 0 0 -532 0Z\"/>");
            g.push_str(&rect(60.0, 520.0, 680.0, 14.0));
            g.push_str(&nest(Motif::Turban, 285.0, 252.0, 230.0, 262.0));
            (800.0, 540.0)
        }
        Decor::FloralWreath => {
            for i in 0..16 {
                let a = i as f32 * 360.0 / 16.0;
                let rad = a.to_radians();
                let (x, y) = (350.0 + 270.0 * rad.sin(), 350.0 - 270.0 * rad.cos());
                g.push_str(&leaf(x, y, 78.0, 20.0, a + 62.0));
                g.push_str(&leaf(x, y, 78.0, 20.0, a - 62.0));
                let (bx, by) = (350.0 + 318.0 * (rad + 0.2).sin(), 350.0 - 318.0 * (rad + 0.2).cos());
                g.push_str(&dot(bx, by, 7.0));
            }
            g.push_str(&ring(350.0, 350.0, 272.0, 266.0));
            g.push_str(&nest(Motif::Line, 130.0, 130.0, 440.0, 440.0));
            (700.0, 700.0)
        }
    };
    g.push_str("</g>");
    (w, h, g)
}

// ───────────────────────── 100 generated designs ─────────────────────────
// 10 outline shapes × 10 trims. Each design is a Ganesha drawing inside the outline, with the trim
// (dots, beads, scallops, petals, rays, stars, leaves, lozenges, finials) set along the edge.

pub const GEN_COUNT: u8 = 100;
const SHAPES: [&str; 10] = [
    "Circle", "Wide oval", "Tall oval", "Squircle", "Diamond", "Soft diamond", "Hexagon", "Octagon", "Arch", "Shield",
];
const TRIMS: [&str; 10] = [
    "Plain", "Dotted", "Beaded", "Scallop", "Petal", "Ray", "Star", "Leaf", "Lozenge", "Finial",
];

/// Display name of generated design `i` (0..100).
pub fn gen_label(i: u8) -> String {
    let i = (i % GEN_COUNT) as usize;
    format!("{} · {}", SHAPES[i / 10], TRIMS[i % 10])
}

pub fn gen_height(i: u8) -> f32 {
    match (i % GEN_COUNT) / 10 {
        1 => 24.0,
        8 | 9 => 29.0,
        _ => 27.0,
    }
}

type P = (f32, f32);

fn superellipse(a: f32, b: f32, n: f32, steps: usize) -> Vec<P> {
    (0..steps)
        .map(|k| {
            let t = k as f32 * TAU / steps as f32;
            let (c, s) = (t.cos(), t.sin());
            (350.0 + a * c.signum() * c.abs().powf(2.0 / n), 350.0 + b * s.signum() * s.abs().powf(2.0 / n))
        })
        .collect()
}

fn polygon_dense(r: f32, sides: usize, rot: f32, per_edge: usize) -> Vec<P> {
    let v = regular(350.0, 350.0, r, sides, rot);
    let mut out = Vec::new();
    for i in 0..sides {
        let (a, b) = (v[i], v[(i + 1) % sides]);
        for k in 0..per_edge {
            let t = k as f32 / per_edge as f32;
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    out
}

fn arch_outline() -> Vec<P> {
    let mut v = Vec::new();
    for k in 0..=12 {
        v.push((70.0, 680.0 - k as f32 * 29.0)); // left side up to y=332
    }
    for k in 1..48 {
        let t = PI - k as f32 * PI / 48.0; // over the top, left→right
        v.push((350.0 + 280.0 * t.cos(), 332.0 - 280.0 * t.sin()));
    }
    for k in 0..=12 {
        v.push((630.0, 332.0 + k as f32 * 29.0));
    }
    for k in 1..24 {
        v.push((630.0 - k as f32 * 560.0 / 24.0, 680.0));
    }
    v
}

fn shield_outline() -> Vec<P> {
    let mut v = Vec::new();
    for k in 0..20 {
        v.push((70.0 + k as f32 * 560.0 / 20.0, 60.0));
    }
    for k in 0..10 {
        v.push((630.0, 60.0 + k as f32 * 32.0));
    }
    for k in 0..30 {
        let t = k as f32 / 30.0;
        // quadratic curve (630,380) → (350,690) via (630,590)
        let (x, y) = ((1.0 - t).powi(2) * 630.0 + 2.0 * t * (1.0 - t) * 630.0 + t * t * 350.0, (1.0 - t).powi(2) * 380.0 + 2.0 * t * (1.0 - t) * 590.0 + t * t * 690.0);
        v.push((x, y));
    }
    for k in 0..30 {
        let t = k as f32 / 30.0;
        let (x, y) = ((1.0 - t).powi(2) * 350.0 + 2.0 * t * (1.0 - t) * 70.0 + t * t * 70.0, (1.0 - t).powi(2) * 690.0 + 2.0 * t * (1.0 - t) * 590.0 + t * t * 380.0);
        v.push((x, y));
    }
    for k in 0..10 {
        v.push((70.0, 380.0 - k as f32 * 32.0));
    }
    v
}

/// Points with outward unit normals.
fn with_normals(pts: &[P]) -> Vec<(P, P)> {
    let n = pts.len();
    let (cx, cy) = pts.iter().fold((0.0, 0.0), |a, p| (a.0 + p.0, a.1 + p.1));
    let (cx, cy) = (cx / n as f32, cy / n as f32);
    (0..n)
        .map(|i| {
            let (p, q, r) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (tx, ty) = (r.0 - p.0, r.1 - p.1);
            let l = (tx * tx + ty * ty).sqrt().max(1e-3);
            let mut nm = (ty / l, -tx / l);
            if nm.0 * (q.0 - cx) + nm.1 * (q.1 - cy) < 0.0 {
                nm = (-nm.0, -nm.1);
            }
            (q, nm)
        })
        .collect()
}

fn offset_path(pn: &[(P, P)], d: f32) -> String {
    let mut s = String::new();
    for (i, ((x, y), (nx, ny))) in pn.iter().enumerate() {
        s.push_str(&format!("{}{} {}", if i == 0 { "M" } else { "L" }, f(x + nx * d), f(y + ny * d)));
    }
    s.push('Z');
    s
}

/// `count` points spaced evenly by arc length along the outline.
fn stations(pn: &[(P, P)], count: usize) -> Vec<(P, P)> {
    let n = pn.len();
    let mut cum = vec![0.0f32];
    for i in 0..n {
        let (a, b) = (pn[i].0, pn[(i + 1) % n].0);
        cum.push(cum[i] + ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt());
    }
    let total = cum[n];
    let mut out = Vec::new();
    let mut j = 0;
    for k in 0..count {
        let target = total * k as f32 / count as f32;
        while j + 1 < n && cum[j + 1] < target {
            j += 1;
        }
        let seg = (cum[j + 1] - cum[j]).max(1e-3);
        let t = ((target - cum[j]) / seg).clamp(0.0, 1.0);
        let (a, b) = (pn[j], pn[(j + 1) % n]);
        let p = (a.0.0 + (b.0.0 - a.0.0) * t, a.0.1 + (b.0.1 - a.0.1) * t);
        let nm = (a.1.0 + (b.1.0 - a.1.0) * t, a.1.1 + (b.1.1 - a.1.1) * t);
        let l = (nm.0 * nm.0 + nm.1 * nm.1).sqrt().max(1e-3);
        out.push((p, (nm.0 / l, nm.1 / l)));
    }
    out
}

/// Twenty named colours for the coloured designs.
const TINTS: [(&str, &str); 20] = [
    ("Maroon", "#7a1f2e"), ("Saffron", "#e07a10"), ("Gold", "#b8860b"), ("Emerald", "#1f7a4d"),
    ("Royal blue", "#1d4ea0"), ("Teal", "#0f766e"), ("Rose", "#be3a63"), ("Purple", "#6d3fa0"),
    ("Copper", "#a8552a"), ("Navy", "#1e2f5c"), ("Olive", "#6b7a1f"), ("Crimson", "#b0182c"),
    ("Magenta", "#a0207a"), ("Bronze", "#8a5a1a"), ("Forest", "#256b3a"), ("Indigo", "#3b3ba0"),
    ("Peach", "#d9774f"), ("Slate", "#475569"), ("Plum", "#6b2150"), ("Sunset", "#d4581c"),
];

/// Number of colours in the Ganesha colour palette.
pub const fn tint_count() -> usize {
    TINTS.len()
}

/// `(name, hex)` of palette colour `i`.
pub fn palette(i: u8) -> (&'static str, &'static str) {
    TINTS[i as usize % TINTS.len()]
}

fn tint_index(i: u8) -> usize {
    let i = (i % GEN_COUNT) as usize;
    (i * 3 + i / 10) % TINTS.len()
}

/// Colour (hex) of coloured design `i` (0..100).
pub fn tint_hex(i: u8) -> &'static str {
    TINTS[tint_index(i)].1
}

/// Display name of coloured design `i`, e.g. "Emerald · Hexagon · Beaded".
pub fn tint_label(i: u8) -> String {
    let n = (i % GEN_COUNT) as usize;
    format!("{} · {} · {}", TINTS[tint_index(i)].0, SHAPES[n / 10], TRIMS[n % 10])
}

pub fn build_gen(i: u8) -> Canvas {
    build_variant(i, 0)
}

/// Same frames as `build_gen`, but with a different Ganesha inside.
pub fn build_tint(i: u8) -> Canvas {
    build_variant(i, 2)
}

fn build_variant(i: u8, shift: usize) -> Canvas {
    let i = (i % GEN_COUNT) as usize;
    let (shape, trim) = (i / 10, i % 10);
    let (outline, bx): (Vec<P>, (f32, f32, f32, f32)) = match shape {
        0 => (superellipse(285.0, 285.0, 2.0, 120), (350.0, 350.0, 400.0, 400.0)),
        1 => (superellipse(305.0, 235.0, 2.0, 120), (350.0, 350.0, 390.0, 330.0)),
        2 => (superellipse(235.0, 305.0, 2.0, 120), (350.0, 350.0, 330.0, 410.0)),
        3 => (superellipse(285.0, 285.0, 4.0, 120), (350.0, 350.0, 440.0, 440.0)),
        4 => (superellipse(300.0, 300.0, 1.0, 120), (350.0, 350.0, 340.0, 340.0)),
        5 => (superellipse(295.0, 295.0, 1.45, 120), (350.0, 350.0, 390.0, 390.0)),
        6 => (polygon_dense(295.0, 6, 0.0, 20), (350.0, 350.0, 430.0, 410.0)),
        7 => (polygon_dense(300.0, 8, PI / 8.0, 15), (350.0, 350.0, 440.0, 440.0)),
        8 => (arch_outline(), (350.0, 410.0, 410.0, 440.0)),
        _ => (shield_outline(), (350.0, 340.0, 410.0, 440.0)),
    };
    let base = [Motif::Solid, Motif::Line, Motif::Lotus, Motif::Turban, Motif::Seated][(shape + trim * 2 + shift) % 5];
    let pn = with_normals(&outline);
    let mut g = String::from("<g>");
    // frame: thick band + hairline
    g.push_str(&format!(
        "<path fill=\"#000\" fill-rule=\"evenodd\" d=\"{}{}\"/>",
        offset_path(&pn, 0.0),
        offset_path(&pn, -13.0)
    ));
    g.push_str(&format!(
        "<path fill=\"#000\" fill-rule=\"evenodd\" d=\"{}{}\"/>",
        offset_path(&pn, -26.0),
        offset_path(&pn, -29.0)
    ));
    let ang = |nm: P| nm.0.atan2(-nm.1).to_degrees();
    match trim {
        1 => {
            for (p, n) in stations(&pn, 64) {
                g.push_str(&dot(p.0 + n.0 * 24.0, p.1 + n.1 * 24.0, 6.0));
            }
        }
        2 => {
            for (p, n) in stations(&pn, 40) {
                g.push_str(&dot(p.0 + n.0 * 6.0, p.1 + n.1 * 6.0, 13.0));
            }
        }
        3 => {
            for (p, n) in stations(&pn, 38) {
                g.push_str(&ring(p.0 + n.0 * 16.0, p.1 + n.1 * 16.0, 21.0, 16.0));
            }
        }
        4 => {
            for (p, n) in stations(&pn, 30) {
                g.push_str(&leaf(p.0 + n.0 * 4.0, p.1 + n.1 * 4.0, 56.0, 15.0, ang(n)));
            }
        }
        5 => {
            for (p, n) in stations(&pn, 36) {
                g.push_str(&format!(
                    "<path fill=\"#000\" transform=\"translate({} {}) rotate({})\" d=\"M-11 0L0 -50L11 0Z\"/>",
                    f(p.0 + n.0 * 4.0), f(p.1 + n.1 * 4.0), f(ang(n))
                ));
            }
        }
        6 => {
            for (p, n) in stations(&pn, 12) {
                g.push_str(&star(p.0 + n.0 * 30.0, p.1 + n.1 * 30.0, 21.0, 8.0, 8));
            }
            for (p, n) in stations(&pn, 48) {
                g.push_str(&dot(p.0 + n.0 * 20.0, p.1 + n.1 * 20.0, 3.5));
            }
        }
        7 => {
            for (p, n) in stations(&pn, 22) {
                let a = ang(n);
                g.push_str(&leaf(p.0 + n.0 * 4.0, p.1 + n.1 * 4.0, 52.0, 13.0, a + 55.0));
                g.push_str(&leaf(p.0 + n.0 * 4.0, p.1 + n.1 * 4.0, 52.0, 13.0, a - 55.0));
            }
        }
        8 => {
            for (p, n) in stations(&pn, 24) {
                g.push_str(&format!(
                    "<rect x=\"-10\" y=\"-10\" width=\"20\" height=\"20\" fill=\"#000\" transform=\"translate({} {}) rotate({})\"/>",
                    f(p.0 + n.0 * 24.0), f(p.1 + n.1 * 24.0), f(45.0 + ang(n))
                ));
            }
        }
        9 => {
            for (p, n) in stations(&pn, 56) {
                g.push_str(&dot(p.0 + n.0 * 20.0, p.1 + n.1 * 20.0, 4.5));
            }
            for (p, n) in stations(&pn, 4) {
                g.push_str(&leaf(p.0 + n.0 * 4.0, p.1 + n.1 * 4.0, 58.0, 22.0, ang(n)));
            }
        }
        _ => {}
    }
    g.push_str(&nest(base, bx.0 - bx.2 / 2.0, bx.1 - bx.3 / 2.0, bx.2, bx.3));
    g.push_str("</g>");
    (700.0, 700.0, g)
}
