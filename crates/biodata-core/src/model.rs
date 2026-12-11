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
}

impl TemplateKind {
    pub const ALL: [TemplateKind; 13] = [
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
        }
    }

    pub fn category(self) -> Category {
        match self {
            TemplateKind::RoyalMaroon | TemplateKind::IvoryGold => Category::Royal,
            TemplateKind::NavyGold => Category::Modern,
            TemplateKind::HeritageParchment
            | TemplateKind::SaffronMarigold
            | TemplateKind::FestiveBanner => Category::Traditional,
            TemplateKind::RoseBlossom
            | TemplateKind::BlushOrnate
            | TemplateKind::MarigoldGarland => Category::Floral,
            TemplateKind::EmeraldTemple | TemplateKind::TurquoiseTile => Category::Regional,
            TemplateKind::ClassicRed | TemplateKind::ClassicMinimal => Category::Minimal,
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
        }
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
    pub invocation: Invocation,
    pub custom_invocation: String,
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
            invocation: Invocation::Ganesha,
            custom_invocation: String::new(),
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
}

impl Biodata {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
}
