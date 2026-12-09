use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[default]
    English,
    Hindi,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::English, Language::Hindi];

    pub fn label(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Hindi => "हिन्दी (Hindi)",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::English => "en",
            Language::Hindi => "hi",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TemplateKind {
    /// Deep maroon with gold – the classic wedding-card look.
    #[default]
    RoyalMaroon,
    /// Saffron and marigold orange with a festive double border.
    SaffronMarigold,
    /// Temple green with antique gold, inspired by South Indian silk borders.
    EmeraldTemple,
    /// Plain black and grey serif for a sober, formal look.
    ClassicMinimal,
}

impl TemplateKind {
    pub const ALL: [TemplateKind; 4] = [
        TemplateKind::RoyalMaroon,
        TemplateKind::SaffronMarigold,
        TemplateKind::EmeraldTemple,
        TemplateKind::ClassicMinimal,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TemplateKind::RoyalMaroon => "Royal Maroon & Gold",
            TemplateKind::SaffronMarigold => "Saffron Marigold",
            TemplateKind::EmeraldTemple => "Emerald Temple",
            TemplateKind::ClassicMinimal => "Classic Minimal",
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
    pub invocation: Invocation,
    pub custom_invocation: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: Language::English,
            template: TemplateKind::RoyalMaroon,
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
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub contact_person: String,
    pub mobile: String,
    pub alt_mobile: String,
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
