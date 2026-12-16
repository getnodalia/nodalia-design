// SPDX-License-Identifier: MIT
//! A path inside a cloud. Names come from servers and from other people, so they are checked
//! once here: a [`CloudPath`] can never climb out of the account's folder or of the local cache.

use crate::{Error, Result};

/// Longest name a file system commonly accepts, in bytes.
const MAX_NAME: usize = 255;
/// Deepest folder nesting accepted.
const MAX_DEPTH: usize = 64;

/// A normalised path from the root of an account: `/Budget/2027.xlsx`. The root is `/`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CloudPath(Vec<String>);

impl CloudPath {
    pub fn root() -> Self {
        CloudPath(Vec::new())
    }

    /// Reads `a/b`, `/a/b` or `/a/b/`. Refuses `..`, `.`, backslashes, control characters,
    /// names that are too long and nesting that is too deep.
    pub fn parse(text: &str) -> Result<Self> {
        let mut path = CloudPath::root();
        for name in text.split('/').filter(|s| !s.is_empty()) {
            path = path.join(name)?;
        }
        Ok(path)
    }

    /// This path with one more name at the end.
    pub fn join(&self, name: &str) -> Result<Self> {
        check_name(name)?;
        if self.0.len() >= MAX_DEPTH {
            return Err(Error::Invalid("the folder is nested too deep".into()));
        }
        let mut names = self.0.clone();
        names.push(name.to_string());
        Ok(CloudPath(names))
    }

    /// The folder that holds this path; `None` for the root.
    pub fn parent(&self) -> Option<Self> {
        let (_, rest) = self.0.split_last()?;
        Some(CloudPath(rest.to_vec()))
    }

    /// The last name; empty for the root.
    pub fn name(&self) -> &str {
        self.0.last().map_or("", String::as_str)
    }

    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    pub fn names(&self) -> &[String] {
        &self.0
    }

    /// Whether `self` is `other` or inside it.
    pub fn starts_with(&self, other: &CloudPath) -> bool {
        self.0.len() >= other.0.len() && self.0.iter().zip(&other.0).all(|(a, b)| a == b)
    }

    /// `a%20b/c`, for a URL. No leading slash.
    pub fn encoded(&self) -> String {
        self.0
            .iter()
            .map(|n| percent_encode(n))
            .collect::<Vec<_>>()
            .join("/")
    }

    /// The same path under `base` on this computer. Characters a file system refuses are
    /// escaped, so two cloud names never land on one local file.
    pub fn under(&self, base: &std::path::Path) -> std::path::PathBuf {
        let mut out = base.to_path_buf();
        for name in &self.0 {
            out.push(local_name(name));
        }
        out
    }
}

impl std::fmt::Display for CloudPath {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0.is_empty() {
            return f.write_str("/");
        }
        for name in &self.0 {
            write!(f, "/{name}")?;
        }
        Ok(())
    }
}

fn check_name(name: &str) -> Result<()> {
    let bad = |why: &str| Err(Error::Invalid(format!("the name cannot be used: {why}")));
    if name.is_empty() {
        return bad("it is empty");
    }
    if name == "." || name == ".." {
        return bad("it points outside the folder");
    }
    if name.len() > MAX_NAME {
        return bad("it is too long");
    }
    if name
        .chars()
        .any(|c| c == '/' || c == '\\' || c.is_control())
    {
        return bad("it has a slash or a control character");
    }
    Ok(())
}

fn is_unreserved(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~')
}

/// Percent-encodes everything but letters, digits and `-._~`.
pub fn percent_encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for &b in text.as_bytes() {
        if is_unreserved(b) {
            out.push(char::from(b));
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// Undoes percent-encoding. A `%` that is not followed by two hex digits stays as it is, and
/// bytes that are not UTF-8 become the replacement character.
pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while let Some(&b) = bytes.get(i) {
        let hex = |at: usize| bytes.get(at).and_then(|&h| char::from(h).to_digit(16));
        if b == b'%' {
            if let (Some(hi), Some(lo)) = (hex(i + 1), hex(i + 2)) {
                out.push(u8::try_from(hi * 16 + lo).unwrap_or(b'?'));
                i += 3;
                continue;
            }
        }
        out.push(b);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A cloud name as a file name every desktop system accepts.
fn local_name(name: &str) -> String {
    const DEVICES: [&str; 22] = [
        "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8",
        "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
    ];
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*' | '%') {
            out.push_str(&format!("%{:02X}", u32::from(c)));
        } else {
            out.push(c);
        }
    }
    // Windows drops a trailing dot or space, and keeps a few names for devices.
    if out.ends_with('.') || out.ends_with(' ') {
        let last = out.pop().map_or(0, u32::from);
        out.push_str(&format!("%{last:02X}"));
    }
    let stem = out.split('.').next().unwrap_or("").to_ascii_lowercase();
    if DEVICES.contains(&stem.as_str()) {
        out.insert_str(0, "%5F");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_normalised() {
        let p = CloudPath::parse("//Budget/2027.xlsx/").unwrap();
        assert_eq!(p.to_string(), "/Budget/2027.xlsx");
        assert_eq!(p.name(), "2027.xlsx");
        assert_eq!(p.parent().unwrap().to_string(), "/Budget");
        assert_eq!(CloudPath::parse("").unwrap(), CloudPath::root());
        assert_eq!(CloudPath::root().to_string(), "/");
        assert!(CloudPath::root().parent().is_none());
        assert!(p.starts_with(&CloudPath::parse("Budget").unwrap()));
        assert!(!p.starts_with(&CloudPath::parse("Bud").unwrap()));
    }

    #[test]
    fn hostile_names_are_refused() {
        for bad in ["../etc", "a/../b", "a/./b", "a\\b", "a/\u{0}b", "a/b\n"] {
            assert!(CloudPath::parse(bad).is_err(), "{bad:?}");
        }
        assert!(CloudPath::root().join("a/b").is_err());
        assert!(CloudPath::root().join("").is_err());
        assert!(CloudPath::root().join(&"x".repeat(256)).is_err());
        let deep = "a/".repeat(65);
        assert!(CloudPath::parse(&deep).is_err());
    }

    #[test]
    fn urls_are_encoded_and_decoded() {
        let p = CloudPath::parse("Año 2027/informe final #1.docx").unwrap();
        assert_eq!(p.encoded(), "A%C3%B1o%202027/informe%20final%20%231.docx");
        assert_eq!(
            percent_decode(&p.encoded()),
            "Año 2027/informe final #1.docx"
        );
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz%4"), "%zz%4");
    }

    #[test]
    fn local_names_stay_inside_the_cache_and_never_collide() {
        let base = std::path::Path::new("/cache");
        let p = CloudPath::parse("a:b/CON.txt/end. /q?*").unwrap();
        let local = p.under(base);
        assert!(local.starts_with(base));
        let names: Vec<_> = local
            .strip_prefix(base)
            .unwrap()
            .iter()
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["a%3Ab", "%5FCON.txt", "end.%20", "q%3F%2A"]);
        // A name that already looks escaped is escaped again, so it cannot meet another one.
        let a = CloudPath::parse("a%3Ab").unwrap().under(base);
        assert_ne!(a, CloudPath::parse("a:b").unwrap().under(base));
    }
}
