//! Accounts: permissions, roles and password hashing.

use sha2::{Digest, Sha256};

/// Everything an admin account can be allowed to do.
pub const PERMS: &[&str] = &["view", "edit", "delete", "site_view", "site_edit", "site_publish", "users"];
pub const ROLES: &[&str] = &["admin", "publisher", "editor", "viewer", "custom"];

/// What each ready-made role may do. `custom` takes its list from the account.
pub fn role_perms(role: &str) -> Vec<&'static str> {
    match role {
        "admin" => PERMS.to_vec(),
        "publisher" => vec!["view", "edit", "site_view", "site_edit", "site_publish"],
        "editor" => vec!["view", "site_view", "site_edit"],
        "viewer" => vec!["view", "site_view"],
        _ => vec![],
    }
}

/// The permissions an account really has (unknown names are ignored).
pub fn effective(role: &str, perms_csv: &str) -> Vec<String> {
    if role == "custom" {
        perms_csv.split(',').map(str::trim).filter(|p| PERMS.contains(p)).map(str::to_string).collect()
    } else {
        role_perms(role).into_iter().map(str::to_string).collect()
    }
}

/// Only lower-case letters, digits and `. _ -`, 3–32 characters; `owner` is reserved for the ADMIN_PASSWORD account.
pub fn clean_username(s: &str) -> Option<String> {
    let u = s.trim().to_lowercase();
    let ok = (3..=32).contains(&u.len()) && u.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "._-".contains(c));
    (ok && u != "owner").then_some(u)
}

const ROUNDS: u32 = 60_000;

fn derive(pw: &str, salt: &str, rounds: u32) -> String {
    let mut h = Sha256::digest(format!("{salt}${pw}").as_bytes());
    for _ in 0..rounds {
        let mut d = Sha256::new();
        d.update(h);
        d.update(salt.as_bytes());
        d.update(pw.as_bytes());
        h = d.finalize();
    }
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// `s1$<salt>$<hash>` (salted, 60 000 rounds of SHA-256).
pub fn hash_password(pw: &str, salt: &str) -> String {
    format!("s1${salt}${}", derive(pw, salt, ROUNDS))
}

pub fn verify_password(pw: &str, stored: &str) -> bool {
    let mut it = stored.split('$');
    match (it.next(), it.next(), it.next()) {
        (Some("s1"), Some(salt), Some(hash)) => crate::ct_eq(&derive(pw, salt, ROUNDS), hash),
        _ => {
            // unknown format / no such account: still spend the same time
            let _ = derive(pw, "x", ROUNDS);
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_round_trip() {
        let h = hash_password("correct horse", "abc123");
        assert!(h.starts_with("s1$abc123$"));
        assert!(verify_password("correct horse", &h));
        assert!(!verify_password("correct horsf", &h));
        assert!(!verify_password("x", "garbage"));
    }

    #[test]
    fn roles_and_custom_permissions() {
        assert_eq!(effective("admin", "").len(), PERMS.len());
        assert!(effective("editor", "").contains(&"site_edit".to_string()));
        assert!(!effective("editor", "").contains(&"site_publish".to_string()));
        assert!(!effective("viewer", "").iter().any(|p| p == "delete" || p == "edit"));
        assert_eq!(effective("custom", "view, delete,nonsense"), vec!["view", "delete"]);
        assert!(effective("who-knows", "view").is_empty());
    }

    #[test]
    fn usernames() {
        assert_eq!(clean_username("  Priya.S "), Some("priya.s".into()));
        assert!(clean_username("ab").is_none() && clean_username("owner").is_none() && clean_username("a b c").is_none());
    }
}
