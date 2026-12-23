// SPDX-License-Identifier: MIT
use super::*;

#[test]
fn lookup_accepts_system_and_browser_tags() {
    let cases = [
        ("pt-BR", "pt-BR"),
        ("pt_BR.UTF-8", "pt-BR"),
        ("pt", "pt-BR"),
        ("pt-PT", "pt-PT"),
        ("pt-AO", "pt-PT"),
        ("de", "de-DE"),
        ("de-AT", "de-AT"),
        ("de_CH.UTF-8", "de-CH"),
        ("de-LI", "de-CH"),
        ("fr-CH", "fr-CH"),
        ("fr-LI", "fr-CH"),
        ("fr-BE", "fr-BE"),
        ("it_CH.UTF-8", "it-CH"),
        ("it-LI", "it-CH"),
        ("en-CH", "en-CH"),
        ("nl_NL.UTF-8", "nl-NL"),
        ("nl", "nl-NL"),
        ("en-AU", "en-AU"),
        ("en_GB.UTF-8", "en-GB"),
        ("en-IN", "en-IN"),
        ("en-CA", "en-CA"),
        ("zh-Hant", "zh-TW"),
        ("zh-HK", "zh-HK"),
        ("zh", "zh-CN"),
        // Extensions don't replace the region or script; an explicit territory beats the script.
        ("en-GB-u-ca-gregory", "en-GB"),
        ("zh-Hant-u-nu-latn", "zh-TW"),
        ("zh-Hant-CN", "zh-CN"),
        ("zh-Hans-TW", "zh-TW"),
        ("cs_CZ.UTF-8", "cs-CZ"),
        ("pl_PL.UTF-8", "pl-PL"),
        ("sr_RS.UTF-8", "sr-Cyrl-RS"),
        ("sr_RS@latin", "sr-Latn-RS"),
        ("sr-Latn-RS", "sr-Latn-RS"),
        ("nn_NO.UTF-8", "nb-NO"),
        ("en_ES", "en-ES"),
        ("en_US@rg=eszzzz", "en-ES"),
        ("en_US@calendar=gregorian;rg=dezzzz", "en-DE"),
        ("en-US-u-ca-gregory-rg-mxzzzz", "es-MX"),
        ("eu", "eu-ES"),
        ("C", "en-US"),
        ("", "en-US"),
        ("xx-YY", "en-US"),
    ];
    for (tag, expected) in cases {
        assert_eq!(lookup(tag).tag, expected, "{tag}");
    }
    assert_eq!(find("DE-de").map(|r| r.tag), Some("de-DE"));
    assert!(find("xx").is_none());
}

#[test]
fn every_region_is_consistent() {
    let mut tags = std::collections::HashSet::new();
    for r in all() {
        assert!(tags.insert(r.tag), "duplicate {}", r.tag);
        assert_ne!(r.decimal, r.group, "{}", r.tag);
        assert!(r.currency_format.contains(r.currency), "{}", r.tag);
        assert!(
            r.months.iter().all(|m| !m.is_empty()) && r.months_abbr.iter().all(|m| !m.is_empty()),
            "{}",
            r.tag
        );
        assert!(
            r.weekdays.iter().all(|m| !m.is_empty()) && r.weekdays_abbr.iter().all(|m| !m.is_empty()),
            "{}",
            r.tag
        );
        assert_eq!(find(r.tag).map(|x| x.tag), Some(r.tag));
    }
}

#[test]
fn month_names_match_loosely() {
    let de = find("de-DE").unwrap();
    assert_eq!(de.month_from_name("März"), Some(3));
    assert_eq!(de.month_from_name("mär"), Some(3));
    assert_eq!(de.month_from_name("DEZ"), Some(12));
    assert_eq!(de.month_from_name("de"), None);
    let gb = find("en-GB").unwrap();
    assert_eq!(gb.month_from_name("Sept"), Some(9));
    assert_eq!(gb.month_from_name("sep"), Some(9));
    let ru = find("ru-RU").unwrap();
    assert_eq!(ru.month_from_name("сентября"), Some(9));
    assert_eq!(ru.month_from_name("сент."), Some(9));
    // Abbreviations typed with a period the table doesn't carry.
    assert_eq!(ru.month_from_name("мар."), Some(3));
    assert_eq!(ru.month_from_name("июн."), Some(6));
    assert_eq!(find("fr-FR").unwrap().month_from_name("juin."), Some(6));
    assert_eq!(default_region().month_from_name("Mar."), None);
    assert_eq!(de.month_from_name("."), None);
    assert_eq!(default_region().month_from_name("Ma"), None);
    assert_eq!(default_region().month_from_name("May"), Some(5));
}

#[test]
fn space_like_and_apostrophe_groups_are_interchangeable() {
    let fr = find("fr-FR").unwrap();
    assert!(fr.is_group('\u{a0}') && fr.is_group(' ') && fr.is_group('\u{202f}'));
    assert!(!find("de-DE").unwrap().is_group(' '));
    let ch = find("de-CH").unwrap();
    assert!(ch.is_group('\'') && ch.is_group('\u{2019}'));
    assert!(!ch.is_group(' ') && !find("de-DE").unwrap().is_group('\''));
}

/// A language in a territory with no table: its names, the territory's formats.
#[test]
fn unlisted_pairs_take_the_territory_formats() {
    let r = lookup("de-US");
    assert_eq!((r.decimal, r.short_date, r.currency, r.months[2]), ('.', "m/d/yyyy", "$", "März"));
    assert!(std::ptr::eq(r, lookup("de_US.UTF-8")), "kept once");
    let r = lookup("en-BR");
    assert_eq!((r.decimal, r.currency, r.months[0]), (',', "R$", "January"));
    // A language with no names here still gets its territory's numbers.
    assert_eq!(lookup("ast_ES.UTF-8").tag, "es-ES");
    for junk in ["-", "@", "@rg=", "@rg=é", "-u-rg", "a-u-rg-é", "ü_ß", &"x-".repeat(9000)] {
        lookup(junk);
    }
}

#[test]
fn numbers_round_trip_in_every_region() {
    for r in all() {
        for (n, d) in [(0.0, 0), (1234567.891, 3), (-1234.5, 2), (0.25, 2), (999.0, 0), (1e15, 0)] {
            let text = r.format_number(n, d);
            assert_eq!(r.parse_number(&text), Some(n), "{} {text}", r.tag);
        }
        assert_eq!(r.parse_number(&r.localize("1234.5")), Some(1234.5), "{}", r.tag);
        assert_eq!(r.parse_field(&r.localize("-1234.5")), Some(-1234.5), "{}", r.tag);
        assert_eq!(r.parse_field("0.5"), Some(0.5), "the keypad's point in {}", r.tag);
    }
}

#[test]
fn numbers_read_as_the_region_writes_them() {
    let (es, us, india, ch) = (lookup("es-ES"), lookup("en-US"), lookup("en-IN"), lookup("de-CH"));
    assert_eq!(es.format_number(1234567.5, 2), "1.234.567,50");
    assert_eq!(us.format_number(1234567.5, 2), "1,234,567.50");
    assert_eq!(india.format_number(12345678.0, 0), "1,23,45,678");
    assert_eq!(ch.format_number(1234.5, 1), "1'234.5");
    assert_eq!(es.parse_number("1.234"), Some(1234.0));
    assert_eq!(us.parse_number("1.234"), Some(1.234));
    assert_eq!(es.parse_number(",5"), Some(0.5));
    assert_eq!(es.parse_number("1,5e3"), Some(1500.0));
    assert_eq!(es.parse_number("\u{2212}3,5"), Some(-3.5));
    assert_eq!(india.parse_number("1,23,45,678"), Some(12345678.0));
    for bad in [
        "", "-", ",", ".", "1.23", "1.2345", "1234.567", "1..234", ".234", "1,2,3", "1,234.5", "inf", "nan", "NaN", "1e", "--1", "1e999", "12a",
    ] {
        assert_eq!(es.parse_number(bad), None, "{bad:?}");
    }
    assert_eq!(es.parse_field("2.5"), Some(2.5));
    assert_eq!(es.parse_field("+2,5"), Some(2.5));
    assert_eq!(es.parse_field("1.234,5"), Some(1234.5));
    for bad in ["inf", "-inf", "nan", "infinity", "", "a"] {
        assert_eq!(es.parse_field(bad), None, "{bad:?}");
    }
}

#[test]
fn dates_and_times_as_the_region_writes_them() {
    let cases = [
        ("es-ES", "25/09/2026", "viernes, 25 de septiembre de 2026", "17:05"),
        ("en-US", "9/25/2026", "Friday, September 25, 2026", "5:05 PM"),
        ("de-DE", "25.09.2026", "Freitag, 25. September 2026", "17:05"),
        ("pl-PL", "25.09.2026", "piątek, 25 września 2026", "17:05"),
        ("fi-FI", "25.9.2026", "perjantai 25. syyskuuta 2026", "17.05"),
        ("sv-SE", "2026-09-25", "fredag 25 september 2026", "17:05"),
        ("es-MX", "25/09/2026", "viernes, 25 de septiembre de 2026", "5:05 p.m."),
    ];
    for (tag, short, long, time) in cases {
        let r = lookup(tag);
        assert_eq!(r.format_date(2026, 9, 25), short, "{tag}");
        assert_eq!(r.format_long_date(2026, 9, 25, 5), long, "{tag}");
        assert_eq!(r.format_time(17, 5), time, "{tag}");
    }
    assert_eq!(lookup("en-US").format_time(0, 0), "12:00 AM");
    // Out-of-range parts are written, not refused.
    lookup("es-ES").format_long_date(-5, 0, 99, 99);
}

#[test]
fn a_short_date_pattern_from_windows() {
    let es = lookup("es-ES");
    let r = es.with_short_date("yyyy-MM-dd");
    assert_eq!(
        (r.short_date, r.date_order, r.date_sep, r.datetime),
        ("yyyy-mm-dd", DateOrder::Ymd, '-', "yyyy-mm-dd h:mm")
    );
    assert_eq!(es.with_short_date("dd/MM/yyyy"), es);
    assert_eq!(lookup("hu-HU").with_short_date("yyyy. MM. dd.").date_sep, '.');
    for left in [
        "",
        "dd/MM/yy",
        "dd-MMM-yyyy",
        "yyyy/dd/MM",
        "d'x'/MM/yyyy",
        "ddMMyyyy",
        "dd/yyyy",
        "d/dM/yyyy",
        "dddd d/M/yyyy",
    ] {
        assert_eq!(es.with_short_date(left), es, "{left}");
    }
}
