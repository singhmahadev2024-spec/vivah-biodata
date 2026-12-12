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
