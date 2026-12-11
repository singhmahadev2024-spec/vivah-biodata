//! Phonetic typing helper: type Latin letters, get Indic script.
//!
//! Roman input (Hinglish style, case-insensitive) is converted to Devanagari
//! first, then mapped to the other Brahmic scripts through the aligned Unicode
//! blocks. It is a typing *aid*, not a perfect transliterator – names the helper
//! gets wrong can be fixed by hand or typed with the device's own keyboard.
//!
//! Conventions: `aa ee oo` long vowels, `kh gh chh jh th dh ph bh sh` aspirates,
//! a capital `M` inside a word is anusvara (ं) and capital `H` visarga (ः), a final `a` becomes ा (`verma` → वर्मा).

use crate::model::Script;

const CONSONANTS: &[(&str, char)] = &[
    ("ksh", '\0'), // handled specially (क्ष)
    ("chh", 'छ'), ("kh", 'ख'), ("gh", 'घ'), ("ch", 'च'), ("jh", 'झ'), ("th", 'थ'),
    ("dh", 'ध'), ("ph", 'फ'), ("bh", 'भ'), ("sh", 'श'), ("gy", '\u{1}'), ("jn", '\u{1}'),
    ("k", 'क'), ("g", 'ग'), ("c", 'च'), ("j", 'ज'), ("t", 'त'), ("d", 'द'), ("n", 'न'),
    ("p", 'प'), ("b", 'ब'), ("m", 'म'), ("y", 'य'), ("r", 'र'), ("l", 'ल'), ("v", 'व'),
    ("w", 'व'), ("s", 'स'), ("h", 'ह'), ("f", 'फ'), ("z", 'ज'), ("q", 'क'), ("x", 'क'),
];

const VOWELS: &[(&str, char, char)] = &[
    ("aa", 'आ', 'ा'), ("ai", 'ऐ', 'ै'), ("au", 'औ', 'ौ'), ("ee", 'ई', 'ी'), ("ii", 'ई', 'ी'),
    ("oo", 'ऊ', 'ू'), ("uu", 'ऊ', 'ू'), ("a", 'अ', '\0'), ("i", 'इ', 'ि'), ("u", 'उ', 'ु'),
    ("e", 'ए', 'े'), ("o", 'ओ', 'ो'),
];

/// Common surnames and names whose conventional spelling cannot be derived by rule.
const WORDS: &[(&str, &str)] = &[
    ("singh", "सिंह"), ("sharma", "शर्मा"), ("verma", "वर्मा"), ("gupta", "गुप्ता"),
    ("kumar", "कुमार"), ("kumari", "कुमारी"), ("yadav", "यादव"), ("mishra", "मिश्रा"),
    ("tiwari", "तिवारी"), ("pandey", "पांडे"), ("shri", "श्री"), ("smt", "श्रीमती"),
    ("shah", "शाह"), ("patel", "पटेल"), ("joshi", "जोशी"), ("mehta", "मेहता"),
    ("agarwal", "अग्रवाल"), ("delhi", "दिल्ली"), ("mumbai", "मुंबई"), ("lucknow", "लखनऊ"),
    ("jaipur", "जयपुर"), ("hindu", "हिन्दू"), ("india", "भारत"),
];

#[derive(PartialEq, Clone, Copy)]
enum Tok {
    Cons(&'static str),
    Vowel(char, char),
    Anusvara,
    Visarga,
}

fn tokenize(w: &str) -> Vec<(Tok, bool)> {
    // (token, matched-as-"a")
    let b: Vec<char> = w.chars().collect();
    let s: String = b.iter().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let rest = &s[s.char_indices().nth(i).map(|x| x.0).unwrap_or(0)..];
        if b[i] == 'M' && i > 0 {
            out.push((Tok::Anusvara, false));
            i += 1;
            continue;
        }
        if b[i] == 'H' && i > 0 {
            out.push((Tok::Visarga, false));
            i += 1;
            continue;
        }
        let lower = rest.to_ascii_lowercase();
        if let Some((k, d)) = CONSONANTS.iter().find(|(k, _)| lower.starts_with(k)) {
            let _ = d;
            out.push((Tok::Cons(k), false));
            i += k.len();
            continue;
        }
        if let Some((k, ind, m)) = VOWELS.iter().find(|(k, _, _)| lower.starts_with(k)) {
            out.push((Tok::Vowel(*ind, *m), *k == "a"));
            i += k.len();
            continue;
        }
        i += 1; // unknown letter: skip
    }
    out
}

fn cons_str(k: &str) -> &'static str {
    match k {
        "ksh" => "क्ष",
        "gy" | "jn" => "ज्ञ",
        _ => {
            let c = CONSONANTS.iter().find(|(x, _)| *x == k).map(|x| x.1).unwrap_or('?');
            // leak-free: map to a static str via match on the char set
            match c {
                'छ' => "छ", 'ख' => "ख", 'घ' => "घ", 'च' => "च", 'झ' => "झ", 'थ' => "थ",
                'ध' => "ध", 'फ' => "फ", 'भ' => "भ", 'श' => "श", 'क' => "क", 'ग' => "ग",
                'ज' => "ज", 'त' => "त", 'द' => "द", 'न' => "न", 'प' => "प", 'ब' => "ब",
                'म' => "म", 'य' => "य", 'र' => "र", 'ल' => "ल", 'व' => "व", 'स' => "स",
                'ह' => "ह", _ => "?",
            }
        }
    }
}

fn devanagari_word(w: &str) -> String {
    let lw = w.to_ascii_lowercase();
    if let Some((_, d)) = WORDS.iter().find(|(k, _)| *k == lw) {
        return (*d).to_string();
    }
    let mut toks = tokenize(w);
    // Closed final syllable "…aC" reads long: kumar → कुमार, vishal → विशाल.
    let n = toks.len();
    let has_long = toks.iter().any(|(t, _)| matches!(t, Tok::Vowel('आ', _)));
    if n >= 3 && !has_long {
        if let (Tok::Vowel(_, _), true) = (toks[n - 2].0, toks[n - 2].1) {
            if matches!(toks[n - 1].0, Tok::Cons(_)) && matches!(toks[n - 3].0, Tok::Cons(_)) {
                toks[n - 2] = (Tok::Vowel('आ', 'ा'), false);
            }
        }
    }
    let mut out = String::new();
    let mut pending = false; // last char is a consonant with inherent 'a'
    let last = toks.len().saturating_sub(1);
    for (idx, (t, is_a)) in toks.iter().enumerate() {
        match *t {
            Tok::Cons(k) => {
                if pending {
                    out.push('्');
                }
                out.push_str(cons_str(k));
                pending = true;
            }
            Tok::Vowel(ind, matra) => {
                if pending {
                    if *is_a {
                        if idx == last {
                            out.push('ा');
                        }
                    } else {
                        out.push(matra);
                    }
                } else {
                    out.push(ind);
                }
                pending = false;
            }
            Tok::Anusvara => {
                out.push('ं');
                pending = false;
            }
            Tok::Visarga => {
                out.push('ः');
                pending = false;
            }
        }
    }
    out
}

fn script_offset(s: Script) -> Option<u32> {
    Some(match s {
        Script::Devanagari => 0,
        Script::Bengali => 0x80,
        Script::Gurmukhi => 0x100,
        Script::Gujarati => 0x180,
        Script::Odia => 0x200,
        Script::Tamil => 0x280,
        Script::Telugu => 0x300,
        Script::Kannada => 0x380,
        Script::Malayalam => 0x400,
        _ => return None,
    })
}

fn map_char(c: char, script: Script, off: u32) -> char {
    let cp = c as u32;
    if !(0x0900..0x0980).contains(&cp) {
        return c;
    }
    if script == Script::Tamil {
        // Tamil has no aspirated or voiced stops: use the nearest plain letter.
        let t = match c {
            'ख' | 'ग' | 'घ' => 'க', 'छ' => 'ச', 'झ' => 'ஜ', 'ठ' | 'ड' | 'ढ' => 'ட',
            'थ' | 'द' | 'ध' => 'த', 'फ' | 'ब' | 'भ' => 'ப', 'श' | 'ष' => 'ஷ', _ => '\0',
        };
        if t != '\0' {
            return t;
        }
    }
    if script == Script::Bengali && c == 'व' {
        return 'ব';
    }
    char::from_u32(cp + off).unwrap_or(c)
}

/// Whether phonetic typing is available for the script.
pub fn supports(script: Script) -> bool {
    script_offset(script).is_some()
}

/// Transliterate one Latin word into `script`. Returns the input unchanged for
/// unsupported scripts.
pub fn transliterate_word(word: &str, script: Script) -> String {
    let Some(off) = script_offset(script) else {
        return word.to_string();
    };
    let dev = devanagari_word(word);
    if off == 0 {
        dev
    } else {
        dev.chars().map(|c| map_char(c, script, off)).collect()
    }
}

/// Convert every whitespace-separated, purely alphabetic ASCII word in `text`.
/// Words containing digits or symbols (emails, dates, "B.Tech") are left alone.
pub fn convert_text(text: &str, script: Script) -> String {
    if !supports(script) || script == Script::Latin {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len() * 2);
    let mut word = String::new();
    let flush = |word: &mut String, out: &mut String| {
        if !word.is_empty() {
            if word.chars().all(|c| c.is_ascii_alphabetic()) {
                out.push_str(&transliterate_word(word, script));
            } else {
                out.push_str(word);
            }
            word.clear();
        }
    };
    for c in text.chars() {
        if c.is_whitespace() {
            flush(&mut word, &mut out);
            out.push(c);
        } else {
            word.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> String {
        transliterate_word(s, Script::Devanagari)
    }

    #[test]
    fn devanagari_names() {
        assert_eq!(d("Ananya"), "अनन्या");
        assert_eq!(d("Rahul"), "रहुल");
        assert_eq!(d("Mahesh"), "महेश");
        assert_eq!(d("Kumar"), "कुमार");
        assert_eq!(d("Vishal"), "विशाल");
        assert_eq!(d("Sharma"), "शर्मा");
        assert_eq!(d("namaste"), "नमस्ते");
        assert_eq!(d("Singh"), "सिंह");
        assert_eq!(d("bhaarat"), "भारत");
    }

    #[test]
    fn other_scripts() {
        assert_eq!(transliterate_word("namaste", Script::Bengali), "নমস্তে");
        assert_eq!(transliterate_word("namaste", Script::Gujarati), "નમસ્તે");
        assert_eq!(transliterate_word("namaste", Script::Tamil), "நமஸ்தே");
        assert_eq!(transliterate_word("khaana", Script::Tamil), "காநா");
        assert_eq!(transliterate_word("namaste", Script::Telugu), "నమస్తే");
        assert_eq!(transliterate_word("namaste", Script::Kannada), "ನಮಸ್ತೇ");
        assert_eq!(transliterate_word("namaste", Script::Malayalam), "നമസ്തേ");
        assert_eq!(transliterate_word("namaste", Script::Gurmukhi), "ਨਮਸ੍ਤੇ");
        assert_eq!(transliterate_word("x", Script::Arabic), "x");
    }

    #[test]
    fn text_conversion_skips_non_words() {
        let t = convert_text("Rahul Sharma rahul@x.com 12/03/1998 B.Tech", Script::Devanagari);
        assert_eq!(t, "रहुल शर्मा rahul@x.com 12/03/1998 B.Tech");
        assert_eq!(convert_text("हिन्दी abc", Script::Latin), "हिन्दी abc");
    }
}
