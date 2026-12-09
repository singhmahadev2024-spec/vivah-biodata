//! Autocomplete suggestions for the editor. All fields remain free text.

pub const MARITAL_STATUS: &[&str] = &[
    "Never Married",
    "Divorced",
    "Widowed",
    "Awaiting Divorce",
    "Annulled",
];
pub const COMPLEXION: &[&str] = &["Very Fair", "Fair", "Wheatish", "Wheatish Brown", "Dark"];
pub const BODY_TYPE: &[&str] = &["Slim", "Average", "Athletic", "Heavy"];
pub const BLOOD_GROUP: &[&str] = &["A+", "A-", "B+", "B-", "AB+", "AB-", "O+", "O-"];
pub const DIET: &[&str] = &[
    "Vegetarian",
    "Non-Vegetarian",
    "Eggetarian",
    "Vegan",
    "Jain",
];
pub const PHYSICAL_STATUS: &[&str] = &["Normal", "Physically Challenged"];
pub const RELIGION: &[&str] = &[
    "Hindu",
    "Muslim",
    "Sikh",
    "Christian",
    "Jain",
    "Buddhist",
    "Parsi",
];
pub const MOTHER_TONGUE: &[&str] = &[
    "Hindi",
    "Bengali",
    "Marathi",
    "Telugu",
    "Tamil",
    "Gujarati",
    "Urdu",
    "Kannada",
    "Odia",
    "Malayalam",
    "Punjabi",
    "Assamese",
    "Maithili",
    "Bhojpuri",
    "Rajasthani",
    "Konkani",
];

pub const RASHI: &[&str] = &[
    "Mesh (Aries)",
    "Vrishabh (Taurus)",
    "Mithun (Gemini)",
    "Kark (Cancer)",
    "Singh (Leo)",
    "Kanya (Virgo)",
    "Tula (Libra)",
    "Vrishchik (Scorpio)",
    "Dhanu (Sagittarius)",
    "Makar (Capricorn)",
    "Kumbh (Aquarius)",
    "Meen (Pisces)",
];

pub const NAKSHATRA: &[&str] = &[
    "Ashwini",
    "Bharani",
    "Krittika",
    "Rohini",
    "Mrigashira",
    "Ardra",
    "Punarvasu",
    "Pushya",
    "Ashlesha",
    "Magha",
    "Purva Phalguni",
    "Uttara Phalguni",
    "Hasta",
    "Chitra",
    "Swati",
    "Vishakha",
    "Anuradha",
    "Jyeshtha",
    "Mula",
    "Purva Ashadha",
    "Uttara Ashadha",
    "Shravana",
    "Dhanishta",
    "Shatabhisha",
    "Purva Bhadrapada",
    "Uttara Bhadrapada",
    "Revati",
];

pub const CHARAN: &[&str] = &["1", "2", "3", "4"];
pub const MANGLIK: &[&str] = &["No", "Yes", "Anshik (Partial)", "Don't Know"];
pub const GAN: &[&str] = &["Dev", "Manushya", "Rakshas"];
pub const NADI: &[&str] = &["Aadi", "Madhya", "Antya"];
pub const FAMILY_TYPE: &[&str] = &["Joint", "Nuclear"];
pub const FAMILY_VALUES: &[&str] = &["Traditional", "Moderate", "Liberal"];
pub const FAMILY_STATUS: &[&str] = &["Middle Class", "Upper Middle Class", "Affluent"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zodiac_and_nakshatra_counts_are_canonical() {
        assert_eq!(RASHI.len(), 12);
        assert_eq!(NAKSHATRA.len(), 27);
        assert_eq!(CHARAN.len(), 4);
    }
}
