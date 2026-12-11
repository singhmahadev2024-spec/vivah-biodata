use crate::date::Date;
use crate::model::{Biodata, Gender};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Issue {
    pub field: &'static str,
    pub message: String,
    pub severity: Severity,
}

fn issue(field: &'static str, severity: Severity, message: impl Into<String>) -> Issue {
    Issue {
        field,
        message: message.into(),
        severity,
    }
}

/// Strip spaces, dashes and a leading +91 / 91 / 0 from an Indian phone number.
pub fn normalize_indian_mobile(raw: &str) -> String {
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() == 12 && digits.starts_with("91") {
        digits[2..].to_string()
    } else if digits.len() == 11 && digits.starts_with('0') {
        digits[1..].to_string()
    } else {
        digits
    }
}

fn valid_mobile(raw: &str) -> bool {
    let n = normalize_indian_mobile(raw);
    n.len() == 10 && matches!(n.as_bytes()[0], b'6'..=b'9')
}

fn plausible_email(e: &str) -> bool {
    let e = e.trim();
    match e.split_once('@') {
        Some((local, domain)) => {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !e.contains(char::is_whitespace)
        }
        None => false,
    }
}

pub fn validate(b: &Biodata, today: &Date) -> Vec<Issue> {
    let mut out = Vec::new();
    let p = &b.personal;

    if p.full_name.trim().is_empty() {
        out.push(issue("full_name", Severity::Error, "Name is required."));
    }

    if p.gender == Gender::Unspecified {
        out.push(issue(
            "gender",
            Severity::Warning,
            "Gender is not selected.",
        ));
    }

    if p.dob.trim().is_empty() {
        out.push(issue("dob", Severity::Warning, "Date of birth is empty."));
    } else {
        match Date::parse(&p.dob) {
            None => out.push(issue(
                "dob",
                Severity::Error,
                "Date of birth is not a valid date. Use DD/MM/YYYY.",
            )),
            Some(d) => {
                match d.age_on(today) {
                    None => out.push(issue(
                        "dob",
                        Severity::Error,
                        "Date of birth is in the future.",
                    )),
                    Some(age) => {
                        // Prohibition of Child Marriage Act, 2006: 21 (male), 18 (female).
                        let min = match p.gender {
                            Gender::Male => Some(21),
                            Gender::Female => Some(18),
                            _ => None,
                        };
                        if let Some(min) = min {
                            if age < min {
                                out.push(issue(
                                "dob",
                                Severity::Warning,
                                format!("Age {age} is below the legal marriage age of {min} in India."),
                            ));
                            }
                        }
                        if age > 80 {
                            out.push(issue(
                                "dob",
                                Severity::Warning,
                                "Please re-check the birth year.",
                            ));
                        }
                    }
                }
            }
        }
    }

    if p.photo.is_none() {
        out.push(issue(
            "photo",
            Severity::Warning,
            "No photograph added. Most biodatas include one.",
        ));
    }

    let c = &b.contact;
    if c.mobile.trim().is_empty() {
        out.push(issue(
            "mobile",
            Severity::Warning,
            "No contact mobile number.",
        ));
    } else if !valid_mobile(&c.mobile) {
        out.push(issue(
            "mobile",
            Severity::Warning,
            "Mobile should be a 10-digit Indian number starting with 6–9.",
        ));
    }
    if !c.alt_mobile.trim().is_empty() && !valid_mobile(&c.alt_mobile) {
        out.push(issue(
            "alt_mobile",
            Severity::Warning,
            "Alternate mobile should be a 10-digit Indian number starting with 6–9.",
        ));
    }
    if !c.email.trim().is_empty() && !plausible_email(&c.email) {
        out.push(issue(
            "email",
            Severity::Warning,
            "Email address looks incomplete.",
        ));
    }

    out
}

/// `(filled, total)` of the fields matrimonial readers look for first.
pub fn completeness(b: &Biodata) -> (usize, usize) {
    let p = &b.personal;
    let fields: [&str; 22] = [
        &p.full_name, &p.dob, &p.time_of_birth, &p.place_of_birth, &p.height, &p.complexion,
        &p.marital_status, &p.religion, &p.caste, &p.gotra, &b.horoscope.rashi,
        &b.horoscope.nakshatra, &b.horoscope.manglik, &b.education.qualification,
        &b.education.occupation, &b.education.income, &b.family.father_name,
        &b.family.father_occupation, &b.family.mother_name, &b.contact.contact_person,
        &b.contact.mobile, &b.contact.address,
    ];
    let filled = fields.iter().filter(|f| !f.trim().is_empty()).count();
    (filled, fields.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> Date {
        Date::new(2026, 12, 9).unwrap()
    }

    #[test]
    fn empty_biodata_requires_name() {
        let issues = validate(&Biodata::default(), &today());
        assert!(issues
            .iter()
            .any(|i| i.field == "full_name" && i.severity == Severity::Error));
    }

    #[test]
    fn underage_groom_is_flagged_but_not_bride_of_same_age() {
        let mut b = Biodata::default();
        b.personal.full_name = "X".into();
        b.personal.dob = "01/01/2007".into(); // 19 years old
        b.personal.gender = Gender::Male;
        assert!(validate(&b, &today())
            .iter()
            .any(|i| i.message.contains("below the legal marriage age of 21")));
        b.personal.gender = Gender::Female;
        assert!(!validate(&b, &today())
            .iter()
            .any(|i| i.message.contains("legal marriage age")));
    }

    #[test]
    fn invalid_and_future_dob_are_errors() {
        let mut b = Biodata::default();
        b.personal.dob = "31/02/1990".into();
        assert!(validate(&b, &today())
            .iter()
            .any(|i| i.field == "dob" && i.severity == Severity::Error));
        b.personal.dob = "01/01/2030".into();
        assert!(validate(&b, &today())
            .iter()
            .any(|i| i.message.contains("future")));
    }

    #[test]
    fn mobile_normalisation_and_validation() {
        assert_eq!(normalize_indian_mobile("+91 98765-43210"), "9876543210");
        assert_eq!(normalize_indian_mobile("09876543210"), "9876543210");
        assert!(valid_mobile("98765 43210"));
        assert!(!valid_mobile("12345 67890"));
        assert!(!valid_mobile("98765"));
    }

    #[test]
    fn email_check() {
        assert!(plausible_email("a@b.in"));
        assert!(!plausible_email("a@b"));
        assert!(!plausible_email("@b.in"));
        assert!(!plausible_email("a b@c.in"));
    }
}
