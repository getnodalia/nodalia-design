// SPDX-License-Identifier: MIT
//! Regional formats: how the person's system writes numbers, dates, times and money.
//!
//! They come from the operating system's regional settings and are independent of the interface
//! language: an app in English on a Spanish system writes `1.234,56` and `25/09/2026`. A
//! [`Region`] says what people type and read. Files, scripts and control protocols stay in their
//! canonical spelling (a decimal point, ISO dates) whatever the region.
//!
//! ```
//! let es = nodalia_region::lookup("es_ES.UTF-8");
//! assert_eq!(es.format_number(1234.5, 2), "1.234,50");
//! assert_eq!(es.parse_number("1.234,5"), Some(1234.5));
//! assert_eq!(es.format_date(2026, 9, 25), "25/09/2026");
//! ```
//!
//! [`system`] is the region of the machine the app runs on. Regions this crate has no table for
//! take the language's names and the territory's formats (`de-US`).

mod generated;
mod regions;
mod system;

use std::sync::{Mutex, PoisonError};

pub use system::{read_system, system};

/// How digits are grouped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grouping {
    /// Groups of three (`1,234,567`).
    Thousands,
    /// The Indian system: three digits, then groups of two (`12,34,567`).
    Indian,
}

/// The order of the parts of a short date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateOrder {
    Mdy,
    Dmy,
    Ymd,
}

/// One region's conventions. See the module documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Region {
    /// BCP 47 tag, `pt-BR`.
    pub tag: &'static str,
    /// The region's name in its own language.
    pub name: &'static str,
    /// Windows locale id, used by `[$-409]`-style format tags.
    pub lcid: u16,
    pub decimal: char,
    pub group: char,
    pub grouping: Grouping,
    pub date_order: DateOrder,
    pub date_sep: char,
    pub time_sep: char,
    /// The system short date as a canonical format code (`dd/mm/yyyy`): built-in format 14.
    pub short_date: &'static str,
    /// The system long date (`[$-F800]`).
    pub long_date: &'static str,
    /// The system short time. It contains `AM/PM` in regions that use a 12-hour clock.
    pub short_time: &'static str,
    /// The system long time (`[$-F400]`).
    pub long_time: &'static str,
    /// Built-in format 22: the short date and a 24-hour time.
    pub datetime: &'static str,
    pub months: [&'static str; 12],
    pub months_abbr: [&'static str; 12],
    /// The month names a date with a day uses (Russian `1 января`, Czech `1. ledna`), where they
    /// differ from `months`.
    pub months_genitive: Option<[&'static str; 12]>,
    /// Sunday first.
    pub weekdays: [&'static str; 7],
    pub weekdays_abbr: [&'static str; 7],
    pub am_pm: [&'static str; 2],
    pub currency: &'static str,
    /// The currency format with the currency's usual decimals (two, or none for the yen and the
    /// won), as a canonical code. Where it starts with a quote the symbol comes before the number,
    /// otherwise after.
    pub currency_format: &'static str,
    /// The same with no decimals (for a typed whole amount).
    pub currency_format_int: &'static str,
}

/// The default region, English (United States): what an app uses where the system says nothing.
pub fn default_region() -> &'static Region {
    &regions::EN_US
}

/// Every region with a table of its own, English (United States) first.
pub fn all() -> impl Iterator<Item = &'static Region> {
    regions::BY_HAND.iter().copied().chain(generated::REGIONS.iter())
}

/// The region with exactly this tag (`pt-BR`; case and `_` don't matter).
pub fn find(tag: &str) -> Option<&'static Region> {
    let t = tag.trim().replace('_', "-");
    all().find(|r| r.tag.eq_ignore_ascii_case(&t))
}

/// The parts of a locale tag that name a region.
#[derive(Debug, Default, PartialEq, Eq)]
struct Tag {
    language: String,
    script: String,
    territory: String,
}

impl Tag {
    /// Reads tags as operating systems and browsers write them: `pt-BR`, `pt_BR.UTF-8`,
    /// `zh-Hant`, `sr_RS@latin`. The region a person chose apart from the language (macOS
    /// `en_US@rg=eszzzz`, BCP 47 `en-US-u-rg-eszzzz`) wins over the tag's own.
    fn read(tag: &str) -> Tag {
        // Locale tags are short; anything long is junk and only its start is read.
        let text: String = tag.trim().chars().take(96).collect::<String>().to_ascii_lowercase().replace('_', "-");
        let (text, modifier) = text.split_once('@').unwrap_or((&text, ""));
        let base = text.split('.').next().unwrap_or("");
        let mut out = Tag::default();
        let mut parts = base.split('-').filter(|p| !p.is_empty());
        out.language = match parts.next().unwrap_or("") {
            "no" | "nn" => "nb",
            "iw" => "he",
            "in" => "id",
            "mo" => "ro",
            l => l,
        }
        .to_string();
        while let Some(p) = parts.next() {
            let alpha = p.chars().all(|c| c.is_ascii_alphabetic());
            if p.len() == 1 {
                // An extension or private-use singleton (`-u-ca-gregory`, `-x-…`) ends the region.
                if parts.by_ref().any(|k| k == "rg")
                    && let Some(rg) = parts.next()
                {
                    out.choose(rg);
                }
                break;
            } else if p.len() == 4 && alpha {
                out.script = p.to_string();
            } else if out.territory.is_empty() && ((p.len() == 2 && alpha) || (p.len() == 3 && p.chars().all(|c| c.is_ascii_digit()))) {
                out.territory = p.to_ascii_uppercase();
            }
        }
        for item in modifier.split(';') {
            match item.split_once('=') {
                Some(("rg", rg)) => out.choose(rg),
                None if item == "latin" => out.script = "latn".into(),
                None if item == "cyrillic" => out.script = "cyrl".into(),
                _ => {}
            }
        }
        out
    }

    /// The territory of a region override: `eszzzz` is Spain.
    fn choose(&mut self, rg: &str) {
        if let Some(t) = rg.get(..2).filter(|t| t.chars().all(|c| c.is_ascii_alphabetic())) {
            self.territory = t.to_ascii_uppercase();
        }
    }

    /// The table for this language in this territory.
    fn exact(&self) -> Option<&'static Region> {
        // Liechtenstein writes like Switzerland, Macau like Hong Kong.
        let territory = match (self.language.as_str(), self.territory.as_str()) {
            (_, "LI") => "CH",
            ("zh", "MO") => "HK",
            ("zh", "SG") => "CN",
            ("pt", "AO" | "CH" | "CV" | "FR" | "GQ" | "GW" | "LU" | "MO" | "MZ" | "ST" | "TL") => "PT",
            (_, t) => t,
        };
        let tag = format!("{}-{territory}", self.language);
        find(&tag).or_else(|| {
            let scripts = all().filter(|r| r.language() == self.language && r.territory() == territory);
            scripts.max_by_key(|r| {
                (
                    r.tag.to_ascii_lowercase().contains(&format!("-{}-", self.script)),
                    r.tag.contains("-Cyrl-"),
                )
            })
        })
    }

    /// The language's main region.
    fn main(&self) -> Option<&'static Region> {
        let tag = match (self.language.as_str(), self.script.as_str()) {
            ("zh", "hant") => "zh-TW",
            ("zh", _) => "zh-CN",
            ("sr", "latn") => "sr-Latn-RS",
            ("ar", _) => "ar-EG",
            (l, _) => return all().find(|r| r.language() == l),
        };
        find(tag)
    }
}

/// The main region of a territory: the one its own language uses.
fn of_territory(territory: &str) -> Option<&'static Region> {
    const ENGLISH: [&str; 9] = ["US", "AU", "CA", "HK", "IE", "NZ", "PH", "SG", "ZA"];
    if ENGLISH.contains(&territory) {
        return find(&format!("en-{territory}"));
    }
    let own = |r: &&Region| r.territory() == territory && r.language() != "en";
    all().find(own).or_else(|| all().find(|r| r.territory() == territory))
}

/// The region for a tag as operating systems and browsers write it: `pt-BR`, `pt_BR.UTF-8`,
/// `de`, `zh-Hant`, `sr_RS@latin`, `en_US@rg=eszzzz`. A language in a territory with no table of
/// its own keeps the language's names and takes the territory's formats. An unknown tag is
/// English (United States).
pub fn lookup(tag: &str) -> &'static Region {
    if let Some(r) = find(tag) {
        return r;
    }
    let tag = Tag::read(tag);
    if let Some(r) = tag.exact() {
        return r;
    }
    match (tag.main(), of_territory(&tag.territory)) {
        (Some(language), Some(territory)) => keep(Region {
            months: language.months,
            months_abbr: language.months_abbr,
            months_genitive: language.months_genitive,
            weekdays: language.weekdays,
            weekdays_abbr: language.weekdays_abbr,
            am_pm: language.am_pm,
            long_date: language.long_date,
            ..*territory
        }),
        (Some(r), None) | (None, Some(r)) => r,
        (None, None) => default_region(),
    }
}

/// Keeps a region made at run time for the life of the program, once. There are as many as
/// settings a person tries, so past a limit the ones already kept stay and the plain region is used.
fn keep(region: Region) -> &'static Region {
    const LIMIT: usize = 256;
    static KEPT: Mutex<Vec<&'static Region>> = Mutex::new(Vec::new());
    if let Some(r) = find(region.tag).filter(|r| **r == region) {
        return r;
    }
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(r) = kept.iter().find(|r| ***r == region) {
        return r;
    }
    if kept.len() >= LIMIT {
        return find(region.tag).unwrap_or(default_region());
    }
    let r: &'static Region = Box::leak(Box::new(region));
    kept.push(r);
    r
}

impl Region {
    /// The language of the tag, `sr` in `sr-Latn-RS`.
    pub fn language(&self) -> &'static str {
        self.tag.split('-').next().unwrap_or("en")
    }

    /// The territory of the tag, `RS` in `sr-Latn-RS`.
    pub fn territory(&self) -> &'static str {
        self.tag.rsplit('-').next().unwrap_or("US")
    }

    /// This region with other separators, as a person can choose them in the system's settings.
    /// Pairs that can't be read back (both the same, a digit, a sign) leave the region as it is.
    pub fn with_separators(&'static self, decimal: char, group: char) -> &'static Region {
        let usable = |c: char| !c.is_alphanumeric() && !matches!(c, '-' | '+' | '%' | '(' | ')' | '"');
        if decimal == group || !usable(decimal) || !usable(group) || is_space_like(decimal) {
            return self;
        }
        let group = if is_space_like(group) { '\u{a0}' } else { group };
        if (decimal, group) == (self.decimal, self.group) {
            return self;
        }
        keep(Region { decimal, group, ..*self })
    }

    /// This region with the number format of `numbers` and the money of `money`, as Unix lets
    /// `LC_NUMERIC`, `LC_TIME` and `LC_MONETARY` differ.
    pub fn with_numbers_and_money(&'static self, numbers: &Region, money: &Region) -> &'static Region {
        keep(Region {
            decimal: numbers.decimal,
            group: numbers.group,
            grouping: numbers.grouping,
            currency: money.currency,
            currency_format: money.currency_format,
            currency_format_int: money.currency_format_int,
            ..*self
        })
    }

    /// This region with a Windows short date pattern (`dd/MM/yyyy`). Only patterns made of a day,
    /// a month and a four-digit year in digits are taken: a two-digit year or a month name would
    /// not read back to the same date.
    pub fn with_short_date(&'static self, pattern: &str) -> &'static Region {
        let Some((code, order, sep)) = short_date_code(pattern) else {
            return self;
        };
        if code == self.short_date {
            return self;
        }
        let datetime = self.datetime.replacen(self.short_date, code, 1);
        keep(Region {
            short_date: code,
            date_order: order,
            date_sep: sep,
            datetime: intern(&datetime),
            ..*self
        })
    }

    /// `n` with `decimals` decimals and its digits grouped: `1.234,50`.
    pub fn format_number(&self, n: f64, decimals: usize) -> String {
        let text = format!("{:.*}", decimals.min(30), n);
        if !n.is_finite() {
            return text;
        }
        let (sign, digits) = text.strip_prefix('-').map_or(("", text.as_str()), |d| ("-", d));
        let (int, frac) = digits.split_once('.').unwrap_or((digits, ""));
        let mut out = String::from(sign);
        for (i, c) in int.chars().enumerate() {
            if i > 0 && self.group_before(int.len() - i) {
                out.push(self.group);
            }
            out.push(c);
        }
        if !frac.is_empty() {
            out.push(self.decimal);
            out.push_str(frac);
        }
        out
    }

    /// Whether a separator goes before the last `digits_left` integer digits.
    pub fn group_before(&self, digits_left: usize) -> bool {
        match self.grouping {
            Grouping::Thousands => digits_left > 0 && digits_left.is_multiple_of(3),
            Grouping::Indian => digits_left == 3 || (digits_left > 3 && (digits_left - 3).is_multiple_of(2)),
        }
    }

    /// A number in its canonical spelling (`1234.5`, `1e-7`) with this region's decimal separator.
    pub fn localize(&self, canonical: &str) -> String {
        canonical.chars().map(|c| if c == '.' { self.decimal } else { c }).collect()
    }

    /// A number written in this region, in its canonical spelling: groups removed, a point for
    /// the decimal separator. `None` when it isn't one, or its groups are in the wrong places.
    pub fn canonical_number(&self, text: &str) -> Option<String> {
        let text = text.trim().replace('\u{2212}', "-");
        let (sign, body) = match text.strip_prefix(['-', '+']) {
            Some(b) => (if text.starts_with('-') { "-" } else { "" }, b.trim_start()),
            None => ("", text.as_str()),
        };
        let (body, exponent) = body.find(['e', 'E']).map_or((body, ""), |i| body.split_at(i));
        let (int, frac) = body.split_once(self.decimal).unwrap_or((body, ""));
        let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
        let mut whole = String::with_capacity(int.len());
        if int.contains(|c| self.is_group(c)) {
            let groups: Vec<&str> = int.split(|c| self.is_group(c)).collect();
            let mut left = groups.iter().map(|g| g.len()).sum::<usize>();
            for (i, g) in groups.iter().enumerate() {
                if g.is_empty() || (i > 0 && !self.group_before(left)) || (i == 0 && g.len() > 3) {
                    return None;
                }
                // Every place that takes a separator has one.
                if (1..g.len()).any(|k| self.group_before(left - k)) {
                    return None;
                }
                left -= g.len();
                whole.push_str(g);
            }
        } else {
            whole.push_str(int);
        }
        if (whole.is_empty() && frac.is_empty()) || !digits(&whole) || !digits(frac) {
            return None;
        }
        let whole = if whole.is_empty() { "0" } else { &whole };
        let point = if frac.is_empty() { "" } else { "." };
        Some(format!("{sign}{whole}{point}{frac}{exponent}"))
    }

    /// The number written in this region: `1.234,5` in Spain, `1,234.5` in the United States.
    pub fn parse_number(&self, text: &str) -> Option<f64> {
        self.canonical_number(text)?.parse().ok().filter(|n: &f64| n.is_finite())
    }

    /// The number typed in a plain field, which never shows groups of digits: the region's
    /// decimal separator and the point (the numeric keypad's) both mark decimals.
    pub fn parse_field(&self, text: &str) -> Option<f64> {
        let text = text.trim();
        let plain = text.replace('\u{2212}', "-").replace(self.decimal, ".");
        let plain = plain.strip_prefix('+').unwrap_or(&plain);
        let start = plain.trim_start_matches('-');
        if start.starts_with(|c: char| c.is_ascii_digit() || c == '.')
            && let Ok(n) = plain.parse::<f64>()
        {
            return Some(n).filter(|n| n.is_finite());
        }
        self.parse_number(text)
    }

    /// The short date, `25/09/2026`. The month is 1 to 12; any other is written as it is.
    pub fn format_date(&self, year: i32, month: u32, day: u32) -> String {
        self.date_with(self.short_date, year, month, day, 0)
    }

    /// The long date, `viernes, 25 de septiembre de 2026`. `weekday` counts from Sunday = 0.
    pub fn format_long_date(&self, year: i32, month: u32, day: u32, weekday: u32) -> String {
        self.date_with(self.long_date, year, month, day, weekday)
    }

    /// The short time, `17:05` or `5:05 PM`.
    pub fn format_time(&self, hour: u32, minute: u32) -> String {
        let h = if self.is_12_hour() { (hour + 11) % 12 + 1 } else { hour };
        let half = if hour % 24 >= 12 { self.am_pm[1] } else { self.am_pm[0] };
        let code = self.short_time.replace("AM/PM", "\u{1}");
        write_code(&code, |c, n| match c {
            'h' => pad(h, n),
            'm' => pad(minute, n),
            ':' => self.time_sep.to_string(),
            '\u{1}' => half.to_string(),
            c => c.to_string().repeat(n),
        })
    }

    fn date_with(&self, code: &str, year: i32, month: u32, day: u32, weekday: u32) -> String {
        let name = |names: &[&'static str], i: u32| names.get(i as usize).copied().unwrap_or("").to_string();
        write_code(code, |c, n| match (c, n) {
            ('d', 1 | 2) => pad(day, n),
            ('d', 3) => name(&self.weekdays_abbr, weekday),
            ('d', _) => name(&self.weekdays, weekday),
            ('m', 1 | 2) => pad(month, n),
            ('m', 3) => name(&self.months_abbr, month.wrapping_sub(1)),
            ('m', _) => self.month_name(month, true).to_string(),
            ('y', _) => format!("{year:04}"),
            (c, n) => c.to_string().repeat(n),
        })
    }

    /// True for the characters that separate groups of digits in this region. A region that
    /// groups with a space also accepts the other space-like characters (NBSP, narrow NBSP, thin
    /// space), as people type and paste any of them; one that groups with an apostrophe accepts
    /// both `'` and `’`.
    pub fn is_group(&self, c: char) -> bool {
        c == self.group || (is_space_like(self.group) && is_space_like(c)) || (is_apostrophe_like(self.group) && is_apostrophe_like(c))
    }

    /// True when the currency symbol comes before the number.
    pub fn currency_first(&self) -> bool {
        self.currency_format.starts_with('"')
    }

    /// Month number (1–12) for a month name as typed: the full name, the abbreviation (with or
    /// without its period) or any prefix of the full name of three or more letters (`Sept`),
    /// ignoring case. `word` is one word: the genitive form used after a day (`января` in
    /// `1 января`) matches too, and the caller reads the day itself.
    pub fn month_from_name(&self, word: &str) -> Option<u32> {
        let w = word.trim().to_lowercase();
        // Where the abbreviations end in a period (`сент.`, `janv.`), any abbreviation may be typed
        // with one (`мар.`, `juin.`). Elsewhere a period is not part of a month name, so en-US
        // `Mar. 4, 2026` stays text as before.
        let dotted = self.months_abbr.iter().any(|a| a.ends_with('.'));
        let stem = if dotted { w.trim_end_matches('.') } else { w.as_str() };
        if stem.is_empty() {
            return None;
        }
        let long_enough = stem.chars().count() >= 3;
        for (i, full) in self.months.iter().enumerate() {
            let full_l = full.to_lowercase();
            let abbr_l = self.months_abbr.get(i).map(|a| a.to_lowercase()).unwrap_or_default();
            let gen_l = self.months_genitive.as_ref().and_then(|g| g.get(i)).map(|g| g.to_lowercase());
            let hit = w == full_l
                || w == abbr_l
                || stem == abbr_l.trim_end_matches('.')
                || gen_l.as_deref() == Some(w.as_str())
                || (long_enough && full_l.starts_with(stem))
                || (long_enough && gen_l.as_deref().is_some_and(|g| g.starts_with(stem)));
            if hit {
                return Some(i as u32 + 1);
            }
        }
        None
    }

    /// The name of month `month` (1–12) for `mmmm`; `with_day` selects the genitive form where
    /// the region has one.
    pub fn month_name(&self, month: u32, with_day: bool) -> &'static str {
        let i = (month as usize).wrapping_sub(1);
        if with_day && let Some(g) = &self.months_genitive {
            return g.get(i).copied().unwrap_or("");
        }
        self.months.get(i).copied().unwrap_or("")
    }

    /// True when the short time uses a 12-hour clock.
    pub fn is_12_hour(&self) -> bool {
        self.short_time.contains("AM/PM")
    }
}

/// A text kept for the life of the program, once.
fn intern(text: &str) -> &'static str {
    static TEXTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let mut texts = TEXTS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(t) = texts.iter().find(|t| **t == text) {
        return t;
    }
    let t: &'static str = Box::leak(text.to_string().into_boxed_str());
    texts.push(t);
    t
}

/// A short date pattern as a format code, with its order and separator.
fn short_date_code(pattern: &str) -> Option<(&'static str, DateOrder, char)> {
    let p = pattern.trim();
    let lengths = [('d', 1..=2), ('M', 1..=2), ('y', 4..=4)];
    if p.len() > 16 || !lengths.iter().all(|(c, n)| n.contains(&p.matches(*c).count())) {
        return None;
    }
    let sep = p.chars().find(|c| !c.is_ascii_alphabetic())?;
    let allowed = |c: char| matches!(c, 'd' | 'M' | 'y' | ' ') || c == sep;
    if !matches!(sep, '/' | '-' | '.') || !p.chars().all(allowed) {
        return None;
    }
    // The letters of each part are together: three runs.
    let parts: Vec<&str> = p.split(sep).map(str::trim).filter(|s| !s.is_empty()).collect();
    let [a, _, _] = parts.as_slice() else { return None };
    if parts.iter().any(|s| s.chars().any(|c| !s.starts_with(c))) {
        return None;
    }
    let order = match a.chars().next()? {
        'd' => DateOrder::Dmy,
        'M' => DateOrder::Mdy,
        _ => DateOrder::Ymd,
    };
    // Day, year, month and year, day, month are nobody's order.
    let middle = parts.get(1)?.chars().next()?;
    let expected = if order == DateOrder::Mdy { 'd' } else { 'M' };
    (middle == expected).then(|| (intern(&p.to_lowercase()), order, sep))
}

fn pad(n: u32, width: usize) -> String {
    if width >= 2 { format!("{n:02}") } else { n.to_string() }
}

/// Writes a format code: runs of a letter go through `part`, quoted text stays as it is.
fn write_code(code: &str, part: impl Fn(char, usize) -> String) -> String {
    let mut out = String::new();
    let mut chars = code.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            out.extend(chars.by_ref().take_while(|c| *c != '"'));
            continue;
        }
        let mut n = 1;
        while c.is_alphabetic() && chars.next_if_eq(&c).is_some() {
            n += 1;
        }
        out.push_str(&part(c, n));
    }
    out
}

fn is_space_like(c: char) -> bool {
    matches!(c, ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}')
}

fn is_apostrophe_like(c: char) -> bool {
    matches!(c, '\'' | '\u{2019}')
}

#[cfg(test)]
mod tests;
