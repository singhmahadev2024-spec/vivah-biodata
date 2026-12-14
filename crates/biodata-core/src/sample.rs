use crate::model::*;

/// Fictional example used by the "Load sample" button.
pub fn sample() -> Biodata {
    let mut b = Biodata {
        settings: Settings::default(),
        ..Biodata::default()
    };
    b.personal = Personal {
        full_name: "Ananya Verma".into(),
        gender: Gender::Female,
        dob: "14/08/1998".into(),
        time_of_birth: "06:42 AM".into(),
        place_of_birth: "Lucknow, Uttar Pradesh".into(),
        height: "5 ft 4 in".into(),
        weight: "56 kg".into(),
        complexion: "Fair".into(),
        body_type: "Slim".into(),
        blood_group: "B+".into(),
        marital_status: "Never Married".into(),
        religion: "Hindu".into(),
        caste: "Kayastha".into(),
        sub_caste: "Srivastava".into(),
        gotra: "Kashyap".into(),
        mother_tongue: "Hindi".into(),
        diet: "Vegetarian".into(),
        physical_status: "Normal".into(),
        maternal_gotra: "Bharadwaj".into(),
        photo: None,
    };
    b.horoscope = Horoscope {
        rashi: "Singh (Leo)".into(),
        nakshatra: "Magha".into(),
        charan: "2".into(),
        manglik: "No".into(),
        gan: "Rakshas".into(),
        nadi: "Antya".into(),
        varna: "Kshatriya".into(),
        kuldevta: "Durga Mata".into(),
        devak: String::new(),
    };
    b.education = Education {
        qualification: "M.Tech (Computer Science)".into(),
        details: "B.Tech – IET Lucknow; M.Tech – IIT Kanpur".into(),
        occupation: "Software Engineer".into(),
        company: "Private IT Company".into(),
        designation: "Senior Engineer".into(),
        income: "₹ 18 Lakh".into(),
        work_location: "Noida".into(),
        more: Vec::new(),
    };
    b.family = Family {
        father_name: "Shri Rakesh Verma".into(),
        father_occupation: "Retired Bank Manager".into(),
        mother_name: "Smt. Sunita Verma".into(),
        mother_occupation: "Homemaker".into(),
        brothers: "1 (younger, studying)".into(),
        sisters: "None".into(),
        family_type: "Nuclear".into(),
        family_values: "Moderate".into(),
        family_status: "Upper Middle Class".into(),
        native_place: "Lucknow".into(),
        maternal_uncle: "Shri Anil Saxena, Kanpur".into(),
        about_family: "A close-knit, well-educated family settled in Lucknow.".into(),
        relatives: "Saxena (Kanpur), Srivastava (Delhi), Mathur (Jaipur)".into(),
        brother_list: vec![Sibling { name: "Aman Verma".into(), occupation: "Student".into(), ..Default::default() }],
        sister_list: Vec::new(),
        children: Vec::new(),
    };
    b.contact = Contact {
        contact_person: "Rakesh Verma (Father)".into(),
        mobile: "+91 98765 43210".into(),
        alt_mobile: String::new(),
        whatsapp: "+91 98765 43210".into(),
        relation: "Father".into(),
        email: "family@example.com".into(),
        address: "12, Example Colony, Gomti Nagar, Lucknow – 226010".into(),
    };
    b.about = About {
        about_me: "I am a grounded, family-oriented person who enjoys reading, classical music and travel. \
                   I value honesty, respect and a balanced life."
            .into(),
        expectations: "Looking for an educated, well-settled and understanding partner from a family \
                       with similar values."
            .into(),
    };
    b
}
