//! Pre-rendered template thumbnails (regenerate with `tools/gen_thumbnails.sh`).

use biodata_core::assets::base64;
use biodata_core::TemplateKind;

macro_rules! pair {
    ($id:literal) => {
        (
            include_bytes!(concat!("../assets/thumbs/", $id, "-photo.webp")) as &[u8],
            include_bytes!(concat!("../assets/thumbs/", $id, "-plain.webp")) as &[u8],
        )
    };
}

fn pair(t: TemplateKind) -> (&'static [u8], &'static [u8]) {
    use TemplateKind::*;
    match t {
        RoyalMaroon => pair!("royal-maroon"),
        SaffronMarigold => pair!("saffron-marigold"),
        EmeraldTemple => pair!("emerald-temple"),
        ClassicMinimal => pair!("classic-minimal"),
        HeritageParchment => pair!("heritage-parchment"),
        IvoryGold => pair!("ivory-gold"),
        RoseBlossom => pair!("rose-blossom"),
        NavyGold => pair!("navy-gold"),
        BlushOrnate => pair!("blush-ornate"),
        TurquoiseTile => pair!("turquoise-tiles"),
        ClassicRed => pair!("classic-red"),
        FestiveBanner => pair!("festive-banner"),
        MarigoldGarland => pair!("marigold-garland"),
        RoyalPurple => pair!("royal-purple"),
        Sandalwood => pair!("sandalwood"),
        PeacockTeal => pair!("peacock-teal"),
        SunriseSaffron => pair!("sunrise-saffron"),
        KesariScallop => pair!("kesari-scallop"),
        PearlDots => pair!("pearl-dots"),
        MidnightGold => pair!("midnight-gold"),
        JadeScallop => pair!("jade-scallop"),
        MonoTriple => pair!("mono-triple"),
        TempleArch => pair!("temple-arch"),
        PetalBlush => pair!("petal-blush"),
        RoyalMedallion => pair!("royal-medallion"),
        ShubhLabh => pair!("shubh-labh"),
        GaneshaDawn => pair!("ganesha-dawn"),
        GaneshaTemple => pair!("ganesha-temple"),
        GaneshaMidnight => pair!("ganesha-midnight"),
        GaneshaLotus => pair!("ganesha-lotus"),
        GaneshaEmerald => pair!("ganesha-emerald"),
        GaneshaIvory => pair!("ganesha-ivory"),
    }
}

pub fn data_uri(t: TemplateKind, with_photo: bool) -> String {
    let (a, b) = pair(t);
    format!("data:image/webp;base64,{}", base64(if with_photo { a } else { b }))
}
