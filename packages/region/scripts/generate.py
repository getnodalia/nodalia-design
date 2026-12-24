#!/usr/bin/env python3
"""Writes crate/src/generated.rs from Unicode CLDR's JSON packages.

    npm pack cldr-numbers-full cldr-dates-full cldr-core cldr-localenames-full   # then unpack them
    python3 -I scripts/generate.py <folder with the unpacked packages> > crate/src/generated.rs

The regions in crate/src/regions.rs are written by hand and stay out of this list.
"""
import glob
import json
import re
import sys

root = sys.argv[1]
VERSION = "49.0.0"


def day_names(cal, width):
    """Names on their own (Finnish `perjantai`, not `perjantaina`), in the case text uses."""
    alone, inside = cal["days"]["stand-alone"][width], cal["days"]["format"][width]
    return [alone[d].lower() if inside[d].islower() else alone[d] for d in DAYS]


def find(sub):
    return next(p for p in sorted(glob.glob(f"{root}/**/package/{sub}", recursive=True)))


NUMBERS = find("main/es/numbers.json").removesuffix("/es/numbers.json")
DATES = find("main/es/ca-gregorian.json").removesuffix("/es/ca-gregorian.json")
NAMES = find("main/es/territories.json").removesuffix("/es/territories.json")
CURRENCY = json.load(open(find("supplemental/currencyData.json")))["supplemental"]["currencyData"]

# tag -> Windows locale id (0x1000: Windows gives it no id of its own).
REGIONS = {
    "es-MX": 0x080A, "es-AR": 0x2C0A, "es-BO": 0x400A, "es-CL": 0x340A, "es-CO": 0x240A, "es-CR": 0x140A,
    "es-CU": 0x5C0A, "es-DO": 0x1C0A, "es-EC": 0x300A, "es-GT": 0x100A, "es-HN": 0x480A, "es-NI": 0x4C0A,
    "es-PA": 0x180A, "es-PE": 0x280A, "es-PR": 0x500A, "es-PY": 0x3C0A, "es-SV": 0x440A, "es-US": 0x540A,
    "es-UY": 0x380A, "es-VE": 0x200A,
    "en-AU": 0x0C09, "en-CA": 0x1009, "en-HK": 0x3C09, "en-IE": 0x1809, "en-NZ": 0x1409, "en-PH": 0x3409,
    "en-SG": 0x4809, "en-ZA": 0x1C09,
    "en-AT": 0x1000, "en-BE": 0x1000, "en-CZ": 0x1000, "en-DE": 0x1000, "en-DK": 0x1000, "en-ES": 0x1000,
    "en-FI": 0x1000, "en-FR": 0x1000, "en-HU": 0x1000, "en-IT": 0x1000, "en-NL": 0x1000, "en-NO": 0x1000,
    "en-PL": 0x1000, "en-PT": 0x1000, "en-RO": 0x1000, "en-SE": 0x1000,
    "de-AT": 0x0C07, "de-LU": 0x1007, "fr-BE": 0x080C, "fr-CA": 0x0C0C, "fr-LU": 0x140C, "nl-BE": 0x0813,
    "ca-ES": 0x0403, "eu-ES": 0x042D, "gl-ES": 0x0456,
    "bg-BG": 0x0402, "bs-Latn-BA": 0x141A, "da-DK": 0x0406, "el-GR": 0x0408, "et-EE": 0x0425, "fi-FI": 0x040B,
    "hr-HR": 0x041A, "hu-HU": 0x040E, "is-IS": 0x040F, "ka-GE": 0x0437, "lt-LT": 0x0427, "lv-LV": 0x0426,
    "mk-MK": 0x042F, "nb-NO": 0x0414, "pl-PL": 0x0415, "ro-RO": 0x0418, "sk-SK": 0x041B, "sl-SI": 0x0424,
    "sr-Cyrl-RS": 0x281A, "sr-Latn-RS": 0x241A, "sv-SE": 0x041D, "tr-TR": 0x041F, "uk-UA": 0x0422,
    "ar-AE": 0x3801, "ar-EG": 0x0C01, "ar-MA": 0x1801, "ar-SA": 0x0401, "he-IL": 0x040D, "hi-IN": 0x0439,
    "id-ID": 0x0421, "ms-MY": 0x043E, "th-TH": 0x041E, "vi-VN": 0x042A, "zh-HK": 0x0C04,
}


def load(base, tag, file):
    """The locale's own file, or the nearest shorter tag's (CLDR leaves out what is inherited)."""
    parts = tag.split("-")
    tries = [tag] + ["-".join([parts[0], parts[-1]])] + ["-".join(parts[:n]) for n in range(len(parts) - 1, 0, -1)]
    if tag == "zh-HK":
        tries = ["zh-Hant-HK"]
    for t in tries:
        try:
            return json.load(open(f"{base}/{t}/{file}"))["main"][t]
        except FileNotFoundError:
            continue
    raise SystemExit(f"no {file} for {tag}")


def plain(s):
    """Without direction marks, every space a plain one."""
    return re.sub("[\u200e\u200f\u061c]", "", s).replace("\u202f", " ").replace("\u00a0", " ")


def code(pattern):
    """A CLDR date or time pattern as a spreadsheet format code."""
    out, i, p = "", 0, plain(pattern)
    while i < len(p):
        c = p[i]
        if c == "'":
            end = p.index("'", i + 1)
            out += f'"{p[i + 1:end]}"' if end > i + 1 else '"\'"'
            i = end + 1
            continue
        n = 1
        while i + n < len(p) and p[i + n] == c:
            n += 1
        if c in "Ec":
            out += "dddd" if n >= 4 else "ddd"
        elif c == "d":
            out += "d" * n
        elif c in "ML":
            out += "m" * n
        elif c == "y":
            out += "yyyy"
        elif c in "Hhk":
            out += "h" * n
        elif c in "ms":
            out += c * n
        elif c == "G":
            pass  # the era: the years are Gregorian
        elif c in "aB":
            out += "AM/PM"
        elif c.isalpha() or ord(c) > 127:
            out += f'"{c * n}"'
        else:
            out += c * n
        i += n
    return re.sub(" +", " ", out.replace('""', "")).strip()


def times(pattern):
    # The code keeps `:`, which shows as the region's own time separator. Bulgarian writes "ч.".
    p = re.sub(r"\s*'[^']*'\s*", " ", plain(pattern)).strip()
    p = re.sub(r"(?<=[Hhm]) (?=[ms])", ":", p.rstrip("."))
    return code(p.replace(".", ":")), "." if re.search(r"[Hh]\.mm", p) else ":"


def currency_of(territory):
    # CLDR lists a territory's preferred currency first.
    for entry in CURRENCY["region"][territory]:
        for name, use in entry.items():
            if "_to" not in use and use.get("_tender") != "false":
                return name
    raise SystemExit(f"no currency for {territory}")


def lit(s):
    return json.dumps(s, ensure_ascii=False).replace("\u00a0", "\\u{a0}")


def ch(c):
    return {"'": "'\\''", "\u00a0": "'\\u{a0}'"}.get(c, f"'{c}'")


def arr(names):
    return "[" + ", ".join(lit(plain(n)) for n in names) + "]"


MONTHS = [str(n) for n in range(1, 13)]
DAYS = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"]
out = [
    "// SPDX-License-Identifier: MIT AND Unicode-3.0",
    f"//! Generated by scripts/generate.py from Unicode CLDR {VERSION} (cldr-json). Do not edit by hand.",
    "",
    "use crate::{DateOrder, Grouping, Region};",
    "",
    f"pub(crate) static REGIONS: [Region; {len(REGIONS)}] = [",
]
for tag, lcid in REGIONS.items():
    lang, territory = tag.split("-")[0], tag.split("-")[-1]
    num = load(NUMBERS, tag, "numbers.json")["numbers"]
    symbols = num["symbols-numberSystem-latn"]
    cal = load(DATES, tag, "ca-gregorian.json")["dates"]["calendars"]["gregorian"]
    names = load(NAMES, tag, "territories.json")["localeDisplayNames"]["territories"]
    languages = load(NAMES, tag, "languages.json")["localeDisplayNames"]["languages"]
    group = symbols["group"].replace("\u202f", "\u00a0").replace("\u2019", "'")
    pattern = plain(num["currencyFormats-numberSystem-latn"]["standard"]).split(";")[0]
    grouping = "Indian" if "#,##,##0" in pattern else "Thousands"

    money = currency_of(territory)
    try:
        symbol = load(NUMBERS, tag, "currencies.json")["numbers"]["currencies"][money].get("symbol", money)
    except KeyError:
        symbol = money
    symbol = plain(symbol)
    digits = int(CURRENCY["fractions"].get(money, CURRENCY["fractions"]["DEFAULT"])["_digits"])

    def money_code(decimals):
        body = "#,##0" + ("." + "0" * decimals if decimals else "")
        first = pattern.strip().startswith("¤")
        gap = " " if re.search(r"¤\s|\s¤", pattern) or (first and symbol[-1].isalpha()) else ""
        return f'"{symbol}"{gap}{body}' if first else f'{body}{gap}"{symbol}"'

    # Bulgarian and Macedonian add "г." (year), which people don't type back.
    short = re.sub(r' "г"\.?$', "", code(cal["dateFormats"]["short"]))
    order = {"d": "Dmy", "m": "Mdy", "y": "Ymd"}[short[0]]
    date_sep = re.search(r"[dmy]\s*([^dmy\s])", short).group(1)
    long_date = code(cal["dateFormats"]["full"])
    short_time, time_sep = times(cal["timeFormats"]["short"])
    long_time, _ = times(cal["timeFormats"]["medium"])
    day_time = re.sub(r"\s*AM/PM\s*", "", short_time)
    fmt, alone = cal["months"]["format"], cal["months"]["stand-alone"]
    nominative = [alone["wide"][m] for m in MONTHS]
    genitive = [fmt["wide"][m] for m in MONTHS]
    periods = cal["dayPeriods"]["format"]["abbreviated"]
    language = languages.get(lang, lang)
    if "Latn" in tag or "Cyrl" in tag:
        language = {"sr-Cyrl-RS": "Српски", "sr-Latn-RS": "Srpski (latinica)"}.get(tag, language)
    language = language if lang == "ka" else language[0].upper() + language[1:]
    name = f"{language} ({names[territory]})"
    out += [
        "    Region {",
        f"        tag: {lit(tag)},",
        f"        name: {lit(name)},",
        f"        lcid: 0x{lcid:04X},",
        f"        decimal: {ch(symbols['decimal'])},",
        f"        group: {ch(group)},",
        f"        grouping: Grouping::{grouping},",
        f"        date_order: DateOrder::{order},",
        f"        date_sep: {ch(date_sep)},",
        f"        time_sep: {ch(time_sep)},",
        f"        short_date: {lit(short)},",
        f"        long_date: {lit(long_date)},",
        f"        short_time: {lit(short_time)},",
        f"        long_time: {lit(long_time)},",
        f"        datetime: {lit(short + ' ' + day_time)},",
        f"        months: {arr(nominative)},",
        f"        months_abbr: {arr([fmt['abbreviated'][m] for m in MONTHS])},",
        f"        months_genitive: {'Some(' + arr(genitive) + ')' if genitive != nominative else 'None'},",
        f"        weekdays: {arr(day_names(cal, 'wide'))},",
        f"        weekdays_abbr: {arr(day_names(cal, 'abbreviated'))},",
        f"        am_pm: {arr([periods['am'], periods['pm']])},",
        f"        currency: {lit(symbol)},",
        f"        currency_format: {lit(money_code(digits))},",
        f"        currency_format_int: {lit(money_code(0))},",
        "    },",
    ]
out.append("];")
print("\n".join(out))
