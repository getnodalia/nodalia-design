// SPDX-License-Identifier: MIT
//! The pure parts: what may be handed to `security`, how a secret is spelled on its standard
//! input, and how error text is cleaned. No system calls, so they are tested everywhere.

/// The Keychain service an item made by this crate lives under. The old items made through
/// `keyring` keep the bare service name, so the two never meet.
pub(crate) fn item_service(service: &str) -> String {
    format!("{service}.secrets")
}

/// Names go inside double quotes on a `security -i` line: keep anything that could end the
/// quote, start an escape or a second command out of them.
pub(crate) fn check_name(what: &str, name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(format!("the {what} is empty"));
    }
    if name.len() > 256
        || name
            .chars()
            .any(|c| c.is_control() || c == '"' || c == '\\')
    {
        return Err(format!(
            "the {what} has characters the Keychain helper cannot take"
        ));
    }
    Ok(())
}

/// A secret is an API key or a token: printable ASCII. Anything else could not be read back
/// the way it was written, so it is refused instead of saved wrong.
pub(crate) fn check_secret(secret: &str) -> Result<(), String> {
    if secret.is_empty() {
        return Err("the secret is empty".into());
    }
    if secret.len() > 8192 || !secret.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        return Err("the secret must be printable ASCII and at most 8 KiB".into());
    }
    Ok(())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from(DIGITS[usize::from(b >> 4)]));
        out.push(char::from(DIGITS[usize::from(b & 0x0f)]));
    }
    out
}

/// The one line `security -i` is given to save a secret. The secret is its hex spelling.
pub(crate) fn add_line(service: &str, account: &str, secret: &str) -> String {
    format!(
        "add-generic-password -U -A -s \"{}\" -a \"{account}\" -X {}\n",
        item_service(service),
        hex(secret.as_bytes())
    )
}

/// Error text from a helper, with the secret (and its hex) taken out and cut short, so a
/// message can be shown or logged without carrying what it is about.
pub(crate) fn scrub(text: &str, secret: Option<&str>) -> String {
    let mut text = text.trim().to_string();
    if let Some(secret) = secret.filter(|s| !s.is_empty()) {
        text = text
            .replace(secret, "<secret>")
            .replace(&hex(secret.as_bytes()), "<secret>");
    }
    if text.chars().count() > 200 {
        text = text.chars().take(200).collect::<String>() + "…";
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_spells_every_byte() {
        assert_eq!(hex(b"sk-A9"), "736b2d4139");
        assert_eq!(hex(&[0, 255]), "00ff");
    }

    #[test]
    fn the_add_line_never_carries_the_secret_itself() {
        let line = add_line("dev.x.App", "ai-openai", "sk-secret-123");
        assert!(!line.contains("sk-secret"));
        assert!(line.contains("-X 736b2d736563726574"));
        assert!(line.contains("\"dev.x.App.secrets\""));
        assert!(line.ends_with('\n') && line.matches('\n').count() == 1);
    }

    #[test]
    fn names_that_could_break_the_quoting_are_refused() {
        assert!(check_name("service", "dev.danielmiguelt.Codigo").is_ok());
        for bad in ["", "a\"b", "a\\b", "a\nb", "a\u{7}b"] {
            assert!(check_name("account", bad).is_err(), "{bad:?}");
        }
        assert!(check_name("account", &"a".repeat(300)).is_err());
    }

    #[test]
    fn secrets_are_printable_ascii() {
        assert!(check_secret("sk-ant-api03-AbC_123").is_ok());
        for bad in ["", "clave-ñ", "a\nb", "a\u{0}b"] {
            assert!(check_secret(bad).is_err(), "{bad:?}");
        }
        assert!(check_secret(&"k".repeat(9000)).is_err());
    }

    #[test]
    fn scrub_removes_the_secret_in_both_spellings_and_cuts_length() {
        let s = scrub("bad sk-abc and 736b2d616263", Some("sk-abc"));
        assert_eq!(s, "bad <secret> and <secret>");
        assert!(scrub(&"x".repeat(500), None).chars().count() <= 201);
    }

    #[test]
    fn old_and_new_items_use_different_services() {
        assert_eq!(item_service("a.b"), "a.b.secrets");
    }
}
