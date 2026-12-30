//! The update windows' words, one table per language in `texts/`. A key a table lacks reads
//! English.

use crate::Language;

macro_rules! tables {
    ($($code:literal),+) => {
        const TABLES: &[(&str, &str)] = &[$(($code, include_str!(concat!("texts/", $code, ".tsv")))),+];
    };
}

tables!(
    "en", "es", "ar", "bg", "bs", "cs", "da", "de", "fi", "fr", "he", "hu", "id", "it", "ja", "ka",
    "ko", "nb", "nl", "pl", "pt-br", "ro", "ru", "sr", "sv", "tr", "uk", "vi", "zh-hans",
    "zh-hant"
);

/// The table for a language code such as `es`, `pt-BR` or `zh_Hant`, when there is one.
pub(crate) fn code(language: &str) -> Option<&'static str> {
    let code = language.trim().to_ascii_lowercase().replace('_', "-");
    let code = code.split(['.', '@']).next().unwrap_or_default();
    let key = match code.split('-').next().unwrap_or_default() {
        "zh" if ["hant", "tw", "hk", "mo"]
            .iter()
            .any(|t| code.split('-').any(|p| p == *t)) =>
        {
            "zh-hant"
        }
        "zh" => "zh-hans",
        "pt" => "pt-br",
        "no" | "nn" => "nb",
        "iw" => "he",
        "in" => "id",
        "mo" => "ro",
        other => other,
    };
    TABLES.iter().map(|(c, _)| *c).find(|c| *c == key)
}

fn row(code: &str, key: &str) -> Option<&'static str> {
    let (_, table) = TABLES.iter().find(|(c, _)| *c == code)?;
    table
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(k, _)| *k == key)
        .map(|(_, text)| text.trim_end_matches('\r'))
        .filter(|text| !text.is_empty())
}

/// The sentence `key` in `language`.
pub(crate) fn text(language: Language, key: &str) -> &'static str {
    row(language.code(), key)
        .or_else(|| row("en", key))
        .unwrap_or_default()
}

/// The sentence `key` with `{app}`, `{version}` and `{minutes}` filled in.
pub(crate) fn fill(language: Language, key: &str, values: &[(&str, &str)]) -> String {
    values
        .iter()
        .fold(text(language, key).to_owned(), |sentence, (name, value)| {
            sentence.replace(&format!("{{{name}}}"), value)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(text: &str) -> Vec<&str> {
        ["{app}", "{version}", "{minutes}"]
            .into_iter()
            .filter(|p| text.contains(p))
            .collect()
    }

    #[test]
    fn every_language_has_every_sentence_with_its_placeholders() {
        let english: Vec<(&str, &str)> = TABLES
            .iter()
            .find(|(c, _)| *c == "en")
            .map(|(_, t)| t.lines().filter_map(|l| l.split_once('\t')).collect())
            .unwrap_or_default();
        assert_eq!(english.len(), 46);
        assert_eq!(TABLES.len(), 30);
        for (code, table) in TABLES {
            assert_eq!(table.lines().count(), english.len(), "{code}");
            for (key, source) in &english {
                let text = row(code, key).unwrap_or_default();
                assert!(!text.is_empty(), "{code}: {key}");
                assert_eq!(placeholders(text), placeholders(source), "{code}: {key}");
            }
        }
    }

    #[test]
    fn codes_are_matched_the_way_the_apps_write_them() {
        assert_eq!(code("es_MX.UTF-8"), Some("es"));
        assert_eq!(code("pt"), Some("pt-br"));
        assert_eq!(code("zh"), Some("zh-hans"));
        assert_eq!(code("zh-TW"), Some("zh-hant"));
        assert_eq!(code("no"), Some("nb"));
        assert_eq!(code("xx"), None);
        assert_eq!(Language::from_code("fr-FR"), Language::Other("fr"));
        assert_eq!(Language::from_code("xx"), Language::English);
    }

    #[test]
    fn a_sentence_is_filled_in_its_language() {
        let language = Language::from_code("de");
        let sentence = fill(
            language,
            "up_to_date",
            &[("app", "Prueba"), ("version", "1.0")],
        );
        assert!(
            sentence.contains("Prueba") && sentence.contains("1.0"),
            "{sentence}"
        );
        assert_ne!(
            sentence,
            fill(
                Language::English,
                "up_to_date",
                &[("app", "Prueba"), ("version", "1.0")]
            )
        );
    }
}
