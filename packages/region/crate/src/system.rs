// SPDX-License-Identifier: MIT
//! The region of the machine the app runs on.

use std::sync::OnceLock;

use crate::{Region, default_region, lookup};

/// Names a region for the app whatever the system says (`es-ES`), for tests and screenshots.
const OVERRIDE: &str = "NODALIA_REGION";

/// The system's region, read once: systems apply a change to the apps started after it.
pub fn system() -> &'static Region {
    static SYSTEM: OnceLock<&'static Region> = OnceLock::new();
    SYSTEM.get_or_init(read_system)
}

/// Reads the system's region now.
pub fn read_system() -> &'static Region {
    let var = |name: &str| std::env::var(name).ok();
    match var(OVERRIDE).filter(|v| names_a_locale(v)) {
        Some(tag) => lookup(&tag),
        None => platform(var),
    }
}

/// A locale variable that names a region (`C` and `POSIX` don't).
fn names_a_locale(v: &str) -> bool {
    let name = v.split(['.', '@']).next().unwrap_or("").trim();
    !name.is_empty() && !name.eq_ignore_ascii_case("c") && !name.eq_ignore_ascii_case("posix")
}

/// The locale variables, which desktops set from their Region panel. `LC_ALL` decides everything;
/// otherwise numbers, dates and money each have their own, and `LANG` stands for those not set.
#[cfg_attr(any(target_os = "macos", windows, target_arch = "wasm32"), allow(dead_code))]
fn from_variables(var: impl Fn(&str) -> Option<String>) -> Option<&'static Region> {
    if let Some(all) = var("LC_ALL").filter(|v| !v.trim().is_empty()) {
        return Some(if names_a_locale(&all) { lookup(&all) } else { default_region() });
    }
    // One that is set to `C` is the plain English format, even where `LANG` says otherwise.
    let read = |name: &str| {
        let v = var(name)
            .filter(|v| !v.trim().is_empty())
            .or_else(|| var("LANG").filter(|v| !v.trim().is_empty()))?;
        Some(if names_a_locale(&v) { lookup(&v) } else { default_region() })
    };
    let (numbers, dates, money) = (read("LC_NUMERIC"), read("LC_TIME"), read("LC_MONETARY"));
    let base = dates.or(numbers).or(money)?;
    Some(base.with_numbers_and_money(numbers.unwrap_or(default_region()), money.unwrap_or(default_region())))
}

#[cfg(not(any(target_os = "macos", windows, target_arch = "wasm32")))]
fn platform(var: impl Fn(&str) -> Option<String>) -> &'static Region {
    from_variables(var).unwrap_or(default_region())
}

/// macOS: Language & Region, with the separators a person chose there. An app opened from a
/// terminal gets the same as one opened from the Dock.
#[cfg(target_os = "macos")]
fn platform(_: impl Fn(&str) -> Option<String>) -> &'static Region {
    let locale = objc2_foundation::NSLocale::currentLocale();
    let region = lookup(&locale.localeIdentifier().to_string());
    with_texts(region, &locale.decimalSeparator().to_string(), &locale.groupingSeparator().to_string())
}

/// Windows: Settings > Time & language > Region, with the symbols of its Additional settings.
#[cfg(windows)]
fn platform(_: impl Fn(&str) -> Option<String>) -> &'static Region {
    use windows_sys::Win32::Globalization::{LOCALE_SDECIMAL, LOCALE_SNAME, LOCALE_SSHORTDATE, LOCALE_STHOUSAND};
    let Some(name) = user_setting(LOCALE_SNAME) else {
        return default_region();
    };
    let read = |kind| user_setting(kind).unwrap_or_default();
    let region = with_texts(lookup(&name), &read(LOCALE_SDECIMAL), &read(LOCALE_STHOUSAND));
    region.with_short_date(&read(LOCALE_SSHORTDATE))
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn user_setting(kind: u32) -> Option<String> {
    let mut buffer = [0u16; 128];
    // SAFETY: a null name is LOCALE_NAME_USER_DEFAULT, the person's own settings. The call writes
    // at most the length given, which is the buffer's, and returns the units written with the
    // final zero, or 0 when it fails.
    let written = unsafe { windows_sys::Win32::Globalization::GetLocaleInfoEx(std::ptr::null(), kind, buffer.as_mut_ptr(), buffer.len() as i32) };
    let text = buffer.get(..usize::try_from(written).ok()?.checked_sub(1)?)?;
    Some(String::from_utf16_lossy(text))
}

/// The browser's language, which carries the region (`es-ES`). A worker has no window.
#[cfg(target_arch = "wasm32")]
fn platform(_: impl Fn(&str) -> Option<String>) -> &'static Region {
    web_sys::window()
        .and_then(|w| w.navigator().language())
        .map_or(default_region(), |tag| lookup(&tag))
}

/// The separators as a system gives them, when each is one character.
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn with_texts(region: &'static Region, decimal: &str, group: &str) -> &'static Region {
    let one = |s: &str| {
        let mut chars = s.chars();
        chars.next().filter(|_| chars.next().is_none())
    };
    let Some(decimal) = one(decimal) else { return region };
    // No grouping chosen: the region's own separator is still read, unless it is the decimal one now.
    let group = one(group).unwrap_or(if region.group == decimal { region.decimal } else { region.group });
    region.with_separators(decimal, group)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pairs: &[(&str, &str)]) -> Option<&'static Region> {
        from_variables(|n| pairs.iter().find(|(k, _)| *k == n).map(|(_, v)| v.to_string()))
    }

    #[test]
    fn locale_variables_set_each_format_apart() {
        assert_eq!(read(&[]), None);
        assert_eq!(read(&[("LANG", "es_ES.UTF-8")]).unwrap().tag, "es-ES");
        assert_eq!(read(&[("LANG", "en_US.UTF-8"), ("LC_ALL", "de_DE.UTF-8")]).unwrap().tag, "de-DE");
        assert_eq!(read(&[("LANG", "es_ES.UTF-8"), ("LC_ALL", "C")]).unwrap().decimal, '.');
        // GNOME: the interface in English, Spanish formats.
        let r = read(&[
            ("LANG", "en_US.UTF-8"),
            ("LC_NUMERIC", "es_ES.UTF-8"),
            ("LC_TIME", "es_ES.UTF-8"),
            ("LC_MONETARY", "es_ES.UTF-8"),
        ]);
        assert_eq!(r, crate::find("es-ES"));
        // Only the numbers: dates and money stay American.
        let r = read(&[("LANG", "en_US.UTF-8"), ("LC_NUMERIC", "es_ES.UTF-8")]).unwrap();
        assert_eq!((r.decimal, r.group, r.short_date, r.currency), (',', '.', "m/d/yyyy", "$"));
        assert_eq!(read(&[("LANG", "es_ES.UTF-8"), ("LC_NUMERIC", "C")]).unwrap().decimal, '.');
        assert_eq!(read(&[("LANG", "es_ES.UTF-8"), ("LC_NUMERIC", "")]).unwrap().decimal, ',');
    }

    /// Runs the real calls of the system the tests are on.
    #[test]
    fn this_machine_has_a_region_that_reads_back() {
        let r = read_system();
        assert_eq!(r.parse_number(&r.format_number(-1234567.25, 2)), Some(-1234567.25), "{r:?}");
        assert_eq!(system(), system());
    }

    #[test]
    fn separators_a_person_chose_are_kept() {
        let es = lookup("es-ES");
        let r = with_texts(es, ".", ",");
        assert_eq!((r.decimal, r.group, r.short_date), ('.', ',', es.short_date));
        assert_eq!(with_texts(es, ".", "").group, ',');
        assert_eq!(with_texts(es, ",", "").group, '.');
        for (d, g) in [("", ""), (",", ","), ("1", "."), ("ab", "."), ("-", "."), (" ", ".")] {
            assert_eq!(with_texts(es, d, g), es, "{d:?} {g:?}");
        }
        let space = with_texts(es, ",", "\u{202f}");
        assert_eq!(space.parse_number("1 234,5"), Some(1234.5));
    }
}
