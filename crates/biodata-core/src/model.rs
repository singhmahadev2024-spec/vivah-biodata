use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    Hindi,
    Marathi,
    Gujarati,
    Bengali,
    Assamese,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
    Punjabi,
    Odia,
    Urdu,
    Nepali,
    Sanskrit,
    Konkani,
    Maithili,
    Dogri,
    Bodo,
    Kashmiri,
    Sindhi,
    Santali,
    Manipuri,
}

/// Writing system, used to pick fonts, text direction and phonetic typing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    Latin,
    Devanagari,
    Bengali,
    Gurmukhi,
    Gujarati,
    Odia,
    Tamil,
    Telugu,
    Kannada,
    Malayalam,
    Arabic,
    OlChiki,
    MeiteiMayek,
}

impl Language {
    /// English plus all 22 scheduled languages of India (Hindi first).
    pub const ALL: [Language; 23] = [
        Language::English,
        Language::Hindi,
        Language::Marathi,
        Language::Gujarati,
        Language::Bengali,
        Language::Assamese,
        Language::Tamil,
        Language::Telugu,
        Language::Kannada,
        Language::Malayalam,
        Language::Punjabi,
        Language::Odia,
        Language::Urdu,
        Language::Nepali,
        Language::Sanskrit,
        Language::Konkani,
        Language::Maithili,
        Language::Dogri,
        Language::Bodo,
        Language::Kashmiri,
        Language::Sindhi,
        Language::Santali,
        Language::Manipuri,
    ];

    pub fn label(self) -> &'static str {
        use Language::*;
        match self {
            English => "English",
            Hindi => "हिन्दी (Hindi)",
            Marathi => "मराठी (Marathi)",
            Gujarati => "ગુજરાતી (Gujarati)",
            Bengali => "বাংলা (Bengali)",
            Assamese => "অসমীয়া (Assamese)",
            Tamil => "தமிழ் (Tamil)",
            Telugu => "తెలుగు (Telugu)",
            Kannada => "ಕನ್ನಡ (Kannada)",
            Malayalam => "മലയാളം (Malayalam)",
            Punjabi => "ਪੰਜਾਬੀ (Punjabi)",
            Odia => "ଓଡ଼ିଆ (Odia)",
            Urdu => "اردو (Urdu)",
            Nepali => "नेपाली (Nepali)",
            Sanskrit => "संस्कृतम् (Sanskrit)",
            Konkani => "कोंकणी (Konkani)",
            Maithili => "मैथिली (Maithili)",
            Dogri => "डोगरी (Dogri)",
            Bodo => "बड़ो (Bodo)",
            Kashmiri => "کٲشُر (Kashmiri)",
            Sindhi => "سنڌي (Sindhi)",
            Santali => "ᱥᱟᱱᱛᱟᱲᱤ (Santali)",
            Manipuri => "ꯃꯦꯇꯦꯏ ꯂꯣꯟ (Manipuri)",
        }
    }

    pub fn code(self) -> &'static str {
        use Language::*;
        match self {
            English => "en",
            Hindi => "hi",
            Marathi => "mr",
            Gujarati => "gu",
            Bengali => "bn",
            Assamese => "as",
            Tamil => "ta",
            Telugu => "te",
            Kannada => "kn",
            Malayalam => "ml",
            Punjabi => "pa",
            Odia => "or",
            Urdu => "ur",
            Nepali => "ne",
            Sanskrit => "sa",
            Konkani => "kok",
            Maithili => "mai",
            Dogri => "doi",
            Bodo => "brx",
            Kashmiri => "ks",
            Sindhi => "sd",
            Santali => "sat",
            Manipuri => "mni",
        }
    }

    pub fn script(self) -> Script {
        use Language::*;
        match self {
            English => Script::Latin,
            Hindi | Marathi | Nepali | Sanskrit | Konkani | Maithili | Dogri | Bodo => {
                Script::Devanagari
            }
            Bengali | Assamese => Script::Bengali,
            Gujarati => Script::Gujarati,
            Tamil => Script::Tamil,
            Telugu => Script::Telugu,
            Kannada => Script::Kannada,
            Malayalam => Script::Malayalam,
            Punjabi => Script::Gurmukhi,
            Odia => Script::Odia,
            Urdu | Kashmiri | Sindhi => Script::Arabic,
            Santali => Script::OlChiki,
            Manipuri => Script::MeiteiMayek,
        }
    }

    pub fn is_rtl(self) -> bool {
        self.script() == Script::Arabic
    }

    /// `false` where the printed field names fall back to English because no
    /// reliable translation is available yet (values can still be typed in the
    /// native script).
    pub fn has_native_labels(self) -> bool {
        use crate::labels::labels;
        labels(self).title != labels(Language::English).title
    }
}

/// Broad style family, used for the tabs/filters in the template gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Royal,
    Traditional,
    Floral,
    Modern,
    Regional,
    Minimal,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Royal,
        Category::Traditional,
        Category::Floral,
        Category::Modern,
        Category::Regional,
        Category::Minimal,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Category::Royal => "Royal",
            Category::Traditional => "Traditional",
            Category::Floral => "Floral",
            Category::Modern => "Modern",
            Category::Regional => "Regional",
            Category::Minimal => "Minimal",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemplateKind {
    /// Deep maroon page with gold – the classic wedding-card look.
    #[default]
    RoyalMaroon,
    /// Saffron and marigold orange with a festive double border.
    SaffronMarigold,
    /// Temple green with antique gold, inspired by South Indian silk borders.
    EmeraldTemple,
    /// Plain black and grey serif for a sober, formal look.
    ClassicMinimal,
    /// Aged-paper parchment with a faded Ganesha watermark.
    HeritageParchment,
    /// Ivory page with ornamental gold corners.
    IvoryGold,
    /// Soft pink watercolour wash with floral corners.
    RoseBlossom,
    /// White page with navy and gold diamond corners.
    NavyGold,
    /// Blush pink with maroon scroll corners.
    BlushOrnate,
    /// Colourful tile border in the Maharashtrian style.
    TurquoiseTile,
    /// White page with red headings and a faded deity watermark.
    ClassicRed,
    /// Festive yellow banner with the Vakratunda shloka.
    FestiveBanner,
    /// Cream page with hanging marigold strands.
    MarigoldGarland,
    /// Deep royal purple with gold band.
    RoyalPurple,
    /// Warm sandalwood cream with a double rule and corners.
    Sandalwood,
    /// Peacock teal with a fine double border and lotus watermark.
    PeacockTeal,
    /// Sunrise saffron wash with scroll corners and the painted Ganesha.
    SunriseSaffron,
    /// Saffron wash with a scalloped border.
    KesariScallop,
    /// Soft rose with a dotted border.
    PearlDots,
    /// Midnight navy with a triple gold rule.
    MidnightGold,
    /// Jade green with a scalloped border.
    JadeScallop,
    /// Black-and-grey triple rule, very formal.
    MonoTriple,
    /// Cream page with a temple-arch Ganesha.
    TempleArch,
    /// Blush page with a lotus-petal Ganesha.
    PetalBlush,
    /// Deep green with a gold medallion Ganesha.
    RoyalMedallion,
    /// Saffron page with Ganesha between two swastikas.
    ShubhLabh,
    /// Ganesha Dawn: large Ganesha as the page background.
    GaneshaDawn,
    /// Ganesha Temple: large Ganesha as the page background.
    GaneshaTemple,
    /// Ganesha Midnight: large Ganesha as the page background.
    GaneshaMidnight,
    /// Ganesha Lotus: large Ganesha as the page background.
    GaneshaLotus,
    /// Ganesha Emerald: large Ganesha as the page background.
    GaneshaEmerald,
    /// Ganesha Ivory Line: large Ganesha as the page background.
    GaneshaIvory,
}

impl TemplateKind {
    pub const ALL: [TemplateKind; 32] = [
        TemplateKind::RoyalMaroon,
        TemplateKind::HeritageParchment,
        TemplateKind::SaffronMarigold,
        TemplateKind::FestiveBanner,
        TemplateKind::MarigoldGarland,
        TemplateKind::IvoryGold,
        TemplateKind::RoseBlossom,
        TemplateKind::BlushOrnate,
        TemplateKind::NavyGold,
        TemplateKind::EmeraldTemple,
        TemplateKind::TurquoiseTile,
        TemplateKind::ClassicRed,
        TemplateKind::ClassicMinimal,
        TemplateKind::RoyalPurple,
        TemplateKind::Sandalwood,
        TemplateKind::PeacockTeal,
        TemplateKind::SunriseSaffron,
        TemplateKind::KesariScallop,
        TemplateKind::PearlDots,
        TemplateKind::MidnightGold,
        TemplateKind::JadeScallop,
        TemplateKind::MonoTriple,
        TemplateKind::TempleArch,
        TemplateKind::PetalBlush,
        TemplateKind::RoyalMedallion,
        TemplateKind::ShubhLabh,
        TemplateKind::GaneshaDawn,
        TemplateKind::GaneshaTemple,
        TemplateKind::GaneshaMidnight,
        TemplateKind::GaneshaLotus,
        TemplateKind::GaneshaEmerald,
        TemplateKind::GaneshaIvory,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TemplateKind::RoyalMaroon => "Royal Maroon & Gold",
            TemplateKind::SaffronMarigold => "Saffron Marigold",
            TemplateKind::EmeraldTemple => "Emerald Temple",
            TemplateKind::ClassicMinimal => "Classic Minimal",
            TemplateKind::HeritageParchment => "Heritage Parchment",
            TemplateKind::IvoryGold => "Ivory & Gold",
            TemplateKind::RoseBlossom => "Rose Blossom",
            TemplateKind::NavyGold => "Navy & Gold",
            TemplateKind::BlushOrnate => "Blush Ornate",
            TemplateKind::TurquoiseTile => "Turquoise Tiles",
            TemplateKind::ClassicRed => "Classic Red",
            TemplateKind::FestiveBanner => "Festive Banner",
            TemplateKind::MarigoldGarland => "Marigold Garland",
            TemplateKind::RoyalPurple => "Royal Purple",
            TemplateKind::Sandalwood => "Sandalwood",
            TemplateKind::PeacockTeal => "Peacock Teal",
            TemplateKind::SunriseSaffron => "Sunrise Saffron",
            TemplateKind::KesariScallop => "Kesari Scallop",
            TemplateKind::PearlDots => "Pearl Dots",
            TemplateKind::MidnightGold => "Midnight Gold",
            TemplateKind::JadeScallop => "Jade Scallop",
            TemplateKind::MonoTriple => "Mono Triple",
            TemplateKind::TempleArch => "Temple Arch",
            TemplateKind::PetalBlush => "Petal Blush",
            TemplateKind::RoyalMedallion => "Royal Medallion",
            TemplateKind::ShubhLabh => "Shubh Labh",
            TemplateKind::GaneshaDawn => "Ganesha Dawn",
            TemplateKind::GaneshaTemple => "Ganesha Temple",
            TemplateKind::GaneshaMidnight => "Ganesha Midnight",
            TemplateKind::GaneshaLotus => "Ganesha Lotus",
            TemplateKind::GaneshaEmerald => "Ganesha Emerald",
            TemplateKind::GaneshaIvory => "Ganesha Ivory Line",
        }
    }

    pub fn category(self) -> Category {
        match self {
            TemplateKind::RoyalMaroon
            | TemplateKind::IvoryGold
            | TemplateKind::RoyalPurple
            | TemplateKind::MidnightGold
            | TemplateKind::RoyalMedallion
            | TemplateKind::GaneshaTemple
            | TemplateKind::GaneshaMidnight => {
                Category::Royal
            }
            TemplateKind::NavyGold => Category::Modern,
            TemplateKind::HeritageParchment
            | TemplateKind::SaffronMarigold
            | TemplateKind::FestiveBanner
            | TemplateKind::Sandalwood
            | TemplateKind::SunriseSaffron
            | TemplateKind::KesariScallop
            | TemplateKind::TempleArch
            | TemplateKind::ShubhLabh
            | TemplateKind::GaneshaDawn
            | TemplateKind::GaneshaIvory => Category::Traditional,
            TemplateKind::RoseBlossom
            | TemplateKind::BlushOrnate
            | TemplateKind::MarigoldGarland
            | TemplateKind::PearlDots
            | TemplateKind::PetalBlush
            | TemplateKind::GaneshaLotus => Category::Floral,
            TemplateKind::EmeraldTemple
            | TemplateKind::TurquoiseTile
            | TemplateKind::PeacockTeal
            | TemplateKind::JadeScallop
            | TemplateKind::GaneshaEmerald => Category::Regional,
            TemplateKind::ClassicRed
            | TemplateKind::ClassicMinimal
            | TemplateKind::MonoTriple => Category::Minimal,
        }
    }

    /// Stable file-name id, used for thumbnails.
    pub fn id(self) -> &'static str {
        match self {
            TemplateKind::RoyalMaroon => "royal-maroon",
            TemplateKind::SaffronMarigold => "saffron-marigold",
            TemplateKind::EmeraldTemple => "emerald-temple",
            TemplateKind::ClassicMinimal => "classic-minimal",
            TemplateKind::HeritageParchment => "heritage-parchment",
            TemplateKind::IvoryGold => "ivory-gold",
            TemplateKind::RoseBlossom => "rose-blossom",
            TemplateKind::NavyGold => "navy-gold",
            TemplateKind::BlushOrnate => "blush-ornate",
            TemplateKind::TurquoiseTile => "turquoise-tiles",
            TemplateKind::ClassicRed => "classic-red",
            TemplateKind::FestiveBanner => "festive-banner",
            TemplateKind::MarigoldGarland => "marigold-garland",
            TemplateKind::RoyalPurple => "royal-purple",
            TemplateKind::Sandalwood => "sandalwood",
            TemplateKind::PeacockTeal => "peacock-teal",
            TemplateKind::SunriseSaffron => "sunrise-saffron",
            TemplateKind::KesariScallop => "kesari-scallop",
            TemplateKind::PearlDots => "pearl-dots",
            TemplateKind::MidnightGold => "midnight-gold",
            TemplateKind::JadeScallop => "jade-scallop",
            TemplateKind::MonoTriple => "mono-triple",
            TemplateKind::TempleArch => "temple-arch",
            TemplateKind::PetalBlush => "petal-blush",
            TemplateKind::RoyalMedallion => "royal-medallion",
            TemplateKind::ShubhLabh => "shubh-labh",
            TemplateKind::GaneshaDawn => "ganesha-dawn",
            TemplateKind::GaneshaTemple => "ganesha-temple",
            TemplateKind::GaneshaMidnight => "ganesha-midnight",
            TemplateKind::GaneshaLotus => "ganesha-lotus",
            TemplateKind::GaneshaEmerald => "ganesha-emerald",
            TemplateKind::GaneshaIvory => "ganesha-ivory",
        }
    }
}

/// Colour scheme applied over any template.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorTheme {
    /// The template's own colours.
    #[default]
    Original,
    Maroon,
    Saffron,
    Emerald,
    RoyalBlue,
    Rose,
    Purple,
    Teal,
    Charcoal,
}

impl ColorTheme {
    pub const ALL: [ColorTheme; 9] = [
        ColorTheme::Original,
        ColorTheme::Maroon,
        ColorTheme::Saffron,
        ColorTheme::Emerald,
        ColorTheme::RoyalBlue,
        ColorTheme::Rose,
        ColorTheme::Purple,
        ColorTheme::Teal,
        ColorTheme::Charcoal,
    ];
    pub fn label(self) -> &'static str {
        match self {
            ColorTheme::Original => "Template colours",
            ColorTheme::Maroon => "Maroon",
            ColorTheme::Saffron => "Saffron",
            ColorTheme::Emerald => "Emerald",
            ColorTheme::RoyalBlue => "Royal blue",
            ColorTheme::Rose => "Rose",
            ColorTheme::Purple => "Purple",
            ColorTheme::Teal => "Teal",
            ColorTheme::Charcoal => "Charcoal",
        }
    }
    /// Swatch colour for pickers.
    pub fn swatch(self) -> &'static str {
        match self {
            ColorTheme::Original => "#d9a441",
            ColorTheme::Maroon => "#7a1f2e",
            ColorTheme::Saffron => "#e8730c",
            ColorTheme::Emerald => "#0f5132",
            ColorTheme::RoyalBlue => "#1f2a4a",
            ColorTheme::Rose => "#c2456a",
            ColorTheme::Purple => "#5b2a86",
            ColorTheme::Teal => "#0e6b73",
            ColorTheme::Charcoal => "#2b2b2b",
        }
    }
}

/// Which Ganesha artwork to show (emblem at the top, or faint watermark).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Art {
    /// Whatever the template uses.
    #[default]
    Template,
    None,
    Solid,
    Line,
    Lotus,
    Turban,
    Seated,
    Painting,
    Leaf,
    Medallion,
    Arch,
    Petals,
    Flanked,
    /// Ganesha ringed by sun rays.
    Rays,
    /// Ganesha inside a lotus mandala.
    Mandala,
    /// Ganesha under a lotus halo.
    Halo,
    /// Ganesha in a scalloped temple frame.
    Shrine,
    /// One of the twenty decorated designs.
    Decor(crate::ornaments::Decor),
    /// One of 100 generated decorated designs (0..100).
    Gen(u8),
    /// One of 100 coloured decorated designs (0..100); carries its own colour.
    Tint(u8),
}

impl Art {
    /// All 100 generated decorated designs.
    pub fn generated() -> impl Iterator<Item = Art> {
        (0..crate::ornaments::GEN_COUNT).map(Art::Gen)
    }

    /// All 100 coloured decorated designs.
    pub fn tinted() -> impl Iterator<Item = Art> {
        (0..crate::ornaments::GEN_COUNT).map(Art::Tint)
    }

    pub const ALL: [Art; 37] = [
        Art::Template,
        Art::None,
        Art::Solid,
        Art::Line,
        Art::Lotus,
        Art::Turban,
        Art::Seated,
        Art::Painting,
        Art::Leaf,
        Art::Medallion,
        Art::Arch,
        Art::Petals,
        Art::Flanked,
        Art::Rays,
        Art::Mandala,
        Art::Halo,
        Art::Shrine,
        Art::Decor(crate::ornaments::Decor::SunBurst),
        Art::Decor(crate::ornaments::Decor::ScallopCrest),
        Art::Decor(crate::ornaments::Decor::DiamondFrame),
        Art::Decor(crate::ornaments::Decor::OvalBeads),
        Art::Decor(crate::ornaments::Decor::SquareFrame),
        Art::Decor(crate::ornaments::Decor::TwinDiyas),
        Art::Decor(crate::ornaments::Decor::LotusBuds),
        Art::Decor(crate::ornaments::Decor::Torana),
        Art::Decor(crate::ornaments::Decor::Hexagon),
        Art::Decor(crate::ornaments::Decor::CuspedArch),
        Art::Decor(crate::ornaments::Decor::TempleGateway),
        Art::Decor(crate::ornaments::Decor::Rosette),
        Art::Decor(crate::ornaments::Decor::BeadGarland),
        Art::Decor(crate::ornaments::Decor::VineLeaves),
        Art::Decor(crate::ornaments::Decor::StarRing),
        Art::Decor(crate::ornaments::Decor::RangoliDiamond),
        Art::Decor(crate::ornaments::Decor::Shield),
        Art::Decor(crate::ornaments::Decor::AuspiciousRing),
        Art::Decor(crate::ornaments::Decor::DawnSun),
        Art::Decor(crate::ornaments::Decor::FloralWreath),
    ];
    pub fn label(self) -> &'static str {
        match self {
            Art::Template => "Template default",
            Art::None => "None",
            Art::Solid => "Ornate",
            Art::Line => "Line art",
            Art::Lotus => "On lotus",
            Art::Turban => "Turbaned",
            Art::Seated => "Seated",
            Art::Painting => "Painting",
            Art::Leaf => "Banyan leaf",
            Art::Medallion => "Medallion",
            Art::Arch => "Temple arch",
            Art::Petals => "Lotus petals",
            Art::Flanked => "With swastik",
            Art::Rays => "Sun rays",
            Art::Mandala => "Mandala",
            Art::Halo => "Lotus halo",
            Art::Shrine => "Shrine frame",
            Art::Decor(d) => d.label(),
            Art::Gen(_) => "Decorated",
            Art::Tint(_) => "Coloured",
        }
    }
    /// Display name; unlike `label` this distinguishes the 100 generated designs.
    pub fn name(self) -> String {
        match self {
            Art::Gen(i) => crate::ornaments::gen_label(i),
            Art::Tint(i) => crate::ornaments::tint_label(i),
            a => a.label().to_string(),
        }
    }
    /// Only vector art can be used as a faint page watermark.
    /// Decorated (ornament + Ganesha) designs, as opposed to plain images.
    pub fn is_decorated(self) -> bool {
        matches!(self, Art::Medallion | Art::Arch | Art::Petals | Art::Flanked | Art::Rays | Art::Mandala | Art::Halo | Art::Shrine | Art::Decor(_) | Art::Gen(_) | Art::Tint(_))
    }
    pub fn is_vector(self) -> bool {
        !matches!(self, Art::Painting | Art::Leaf)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum PaperSize {
    #[default]
    A4,
    Letter,
}

impl PaperSize {
    pub const ALL: [PaperSize; 2] = [PaperSize::A4, PaperSize::Letter];
    pub fn label(self) -> &'static str {
        match self {
            PaperSize::A4 => "A4 (210 × 297 mm)",
            PaperSize::Letter => "US Letter (216 × 279 mm)",
        }
    }
    /// Page width and height in millimetres.
    pub fn mm(self) -> (f32, f32) {
        match self {
            PaperSize::A4 => (210.0, 297.0),
            PaperSize::Letter => (215.9, 279.4),
        }
    }
    pub fn css(self) -> &'static str {
        match self {
            PaperSize::A4 => "A4",
            PaperSize::Letter => "letter",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FontSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl FontSize {
    pub const ALL: [FontSize; 3] = [FontSize::Small, FontSize::Medium, FontSize::Large];
    pub fn label(self) -> &'static str {
        match self {
            FontSize::Small => "Small",
            FontSize::Medium => "Medium",
            FontSize::Large => "Large",
        }
    }
    pub fn scale(self) -> f32 {
        match self {
            FontSize::Small => 0.92,
            FontSize::Medium => 1.0,
            FontSize::Large => 1.1,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Invocation {
    #[default]
    Ganesha,
    ShriRam,
    LakshmiNarayan,
    Om,
    IkOnkar,
    Bismillah,
    Custom,
    None,
}

impl Invocation {
    pub const ALL: [Invocation; 8] = [
        Invocation::Ganesha,
        Invocation::ShriRam,
        Invocation::LakshmiNarayan,
        Invocation::Om,
        Invocation::IkOnkar,
        Invocation::Bismillah,
        Invocation::Custom,
        Invocation::None,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Invocation::Ganesha => "श्री गणेशाय नमः (Ganesha)",
            Invocation::ShriRam => "श्री राम (Shri Ram)",
            Invocation::LakshmiNarayan => "श्री लक्ष्मी नारायणाय नमः",
            Invocation::Om => "ॐ (Om)",
            Invocation::IkOnkar => "ੴ (Ik Onkar)",
            Invocation::Bismillah => "Bismillah",
            Invocation::Custom => "Custom text",
            Invocation::None => "None",
        }
    }

    /// Text printed at the top of the biodata. `None` for no invocation.
    pub fn text(self, custom: &str) -> Option<String> {
        match self {
            Invocation::Ganesha => Some("॥ श्री गणेशाय नमः ॥".into()),
            Invocation::ShriRam => Some("॥ श्री राम ॥".into()),
            Invocation::LakshmiNarayan => Some("॥ श्री लक्ष्मी नारायणाय नमः ॥".into()),
            Invocation::Om => Some("ॐ".into()),
            Invocation::IkOnkar => Some("ੴ ਸਤਿਗੁਰ ਪ੍ਰਸਾਦਿ".into()),
            Invocation::Bismillah => Some("بِسْمِ ٱللَّٰهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ".into()),
            Invocation::Custom => {
                let c = custom.trim();
                (!c.is_empty()).then(|| c.to_string())
            }
            Invocation::None => None,
        }
    }

    pub fn is_rtl(self) -> bool {
        matches!(self, Invocation::Bismillah)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    #[default]
    Unspecified,
    Male,
    Female,
    Other,
}

impl Gender {
    pub const ALL: [Gender; 4] = [
        Gender::Unspecified,
        Gender::Male,
        Gender::Female,
        Gender::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Gender::Unspecified => "— select —",
            Gender::Male => "Male",
            Gender::Female => "Female",
            Gender::Other => "Other",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub language: Language,
    pub template: TemplateKind,
    /// Lay the page out with a photograph box (`true`) or without (`false`).
    pub with_photo: bool,
    pub font_size: FontSize,
    pub paper: PaperSize,
    /// Show the deity artwork (emblem and watermark) of the template.
    pub artwork: bool,
    pub theme: ColorTheme,
    /// Ganesha image at the top of the page.
    pub emblem_art: Art,
    /// Faint Ganesha behind the text.
    pub watermark_art: Art,
    pub invocation: Invocation,
    pub custom_invocation: String,
    /// Colour (index into [`crate::ornaments::tint_count`] palette) for the top Ganesha; `None` = design default.
    pub emblem_tint: Option<u8>,
    /// Colour for the faint background Ganesha; `None` = design default.
    pub watermark_tint: Option<u8>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            template: TemplateKind::RoyalMaroon,
            with_photo: true,
            font_size: FontSize::Medium,
            paper: PaperSize::A4,
            artwork: true,
            theme: ColorTheme::Original,
            emblem_art: Art::Template,
            watermark_art: Art::Template,
            invocation: Invocation::Ganesha,
            custom_invocation: String::new(),
            emblem_tint: None,
            watermark_tint: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Personal {
    pub full_name: String,
    pub gender: Gender,
    /// Free text so people can type what they have; parsed by [`crate::Date::parse`].
    pub dob: String,
    pub time_of_birth: String,
    pub place_of_birth: String,
    pub height: String,
    pub weight: String,
    pub complexion: String,
    pub body_type: String,
    pub blood_group: String,
    pub marital_status: String,
    pub religion: String,
    pub caste: String,
    pub sub_caste: String,
    pub gotra: String,
    pub maternal_gotra: String,
    pub mother_tongue: String,
    pub diet: String,
    pub physical_status: String,
    /// `data:image/...;base64,...` URL.
    pub photo: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Horoscope {
    pub rashi: String,
    pub nakshatra: String,
    pub charan: String,
    pub manglik: String,
    pub gan: String,
    pub nadi: String,
    pub varna: String,
    pub kuldevta: String,
    pub devak: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Education {
    pub qualification: String,
    pub details: String,
    pub occupation: String,
    pub company: String,
    pub designation: String,
    pub income: String,
    pub work_location: String,
    /// Further qualifications (up to [`MAX_ROWS`] - 1 more).
    pub more: Vec<EduEntry>,
}

/// Rows that can be added in each list (siblings, children, extra fields, qualifications).
pub const MAX_ROWS: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EduEntry {
    pub course: String,
    pub details: String,
}

/// A brother or sister, with the spouse.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sibling {
    pub name: String,
    pub occupation: String,
    /// Wife (of a brother) or husband (of a sister).
    pub spouse: String,
    pub spouse_occupation: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Child {
    pub name: String,
    /// Age, gender, or living with whom.
    pub details: String,
}

/// Extra, relabellable rows added to individual sections (up to [`MAX_ROWS`] each).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SectionExtras {
    pub personal: Vec<ExtraField>,
    pub about: Vec<ExtraField>,
    pub horoscope: Vec<ExtraField>,
    pub education: Vec<ExtraField>,
    pub family: Vec<ExtraField>,
    pub expectations: Vec<ExtraField>,
    pub contact: Vec<ExtraField>,
}

impl SectionExtras {
    pub const NAMES: [&'static str; 7] = ["Personal details", "About me", "Horoscope", "Education & profession", "Family details", "Partner expectations", "Contact details"];
    pub fn get(&self, i: usize) -> &Vec<ExtraField> {
        match i {
            0 => &self.personal,
            1 => &self.about,
            2 => &self.horoscope,
            3 => &self.education,
            4 => &self.family,
            5 => &self.expectations,
            _ => &self.contact,
        }
    }
    pub fn get_mut(&mut self, i: usize) -> &mut Vec<ExtraField> {
        match i {
            0 => &mut self.personal,
            1 => &mut self.about,
            2 => &mut self.horoscope,
            3 => &mut self.education,
            4 => &mut self.family,
            5 => &mut self.expectations,
            _ => &mut self.contact,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Family {
    pub father_name: String,
    pub father_occupation: String,
    pub mother_name: String,
    pub mother_occupation: String,
    pub brothers: String,
    pub sisters: String,
    pub family_type: String,
    pub family_values: String,
    pub family_status: String,
    pub native_place: String,
    pub maternal_uncle: String,
    pub about_family: String,
    pub relatives: String,
    /// Brothers, each with wife and occupations (up to [`MAX_ROWS`]).
    pub brother_list: Vec<Sibling>,
    /// Sisters, each with husband and occupations (up to [`MAX_ROWS`]).
    pub sister_list: Vec<Sibling>,
    /// The candidate's own children (up to [`MAX_ROWS`]).
    pub children: Vec<Child>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub contact_person: String,
    pub mobile: String,
    pub alt_mobile: String,
    pub whatsapp: String,
    pub relation: String,
    pub email: String,
    pub address: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub about_me: String,
    pub expectations: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ExtraField {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Biodata {
    pub settings: Settings,
    pub personal: Personal,
    pub horoscope: Horoscope,
    pub education: Education,
    pub family: Family,
    pub contact: Contact,
    pub about: About,
    pub extra: Vec<ExtraField>,
    pub section_extra: SectionExtras,
}

impl Biodata {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}
