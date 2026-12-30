//! The Nodalia typefaces as font data.
//!
//! NDL's face is **Nodalia Arco**, drawn by Nodalia (getnodalia/foundation, branch `nodalia/fonts`)
//! and under the SIL Open Font License 1.1: text, controls, titles and numbers. It has one file per
//! weight ([`ARCO_REGULAR`], [`ARCO_MEDIUM`], [`ARCO_SEMIBOLD`], [`ARCO_BOLD`]). It covers Latin,
//! Cyrillic and Greek; keep the app's other faces behind it for the rest. The engineering suite's
//! sibling, Nodalia Arco Técnica, is in `nodalia-theme`.
//!
//! **Inter** and **Sora**, the faces NDL used before, stay here for the apps that have not moved
//! and for documents that ask for them. This crate has no dependency and draws nothing: the app
//! builds its toolkit's font data from these bytes.
//!
//! With egui, Arco is `egui::FontData::from_static(nodalia_typography::ARCO_MEDIUM)`. An instance of
//! Inter or Sora is a copy of the variable font with its `wght` axis set:
//!
//! ```ignore
//! use egui::epaint::text::VariationCoords;
//! let mut data = egui::FontData::from_static(nodalia_typography::INTER);
//! data.tweak.coords = VariationCoords::new([(*b"wght", nodalia_typography::weight::MEDIUM)]);
//! ```
//!
//! Reserved font names apply to Inter and Sora: use the files as they are.

/// Nodalia Arco, regular (400), for text and controls. SIL OFL 1.1, `packages/fonts/nodalia-arco/OFL.txt`.
pub const ARCO_REGULAR: &[u8] =
    include_bytes!("../../../fonts/nodalia-arco/NodaliaArco-Regular.ttf");

/// Nodalia Arco, medium (500). See [`ARCO_REGULAR`].
pub const ARCO_MEDIUM: &[u8] = include_bytes!("../../../fonts/nodalia-arco/NodaliaArco-Medium.ttf");

/// Nodalia Arco, semibold (600). See [`ARCO_REGULAR`].
pub const ARCO_SEMIBOLD: &[u8] =
    include_bytes!("../../../fonts/nodalia-arco/NodaliaArco-SemiBold.ttf");

/// Nodalia Arco, bold (700). See [`ARCO_REGULAR`].
pub const ARCO_BOLD: &[u8] = include_bytes!("../../../fonts/nodalia-arco/NodaliaArco-Bold.ttf");

/// Inter, variable in optical size (`opsz`) and weight (`wght`), for text and controls.
/// SIL OFL 1.1, `packages/fonts/inter/OFL.txt`.
pub const INTER: &[u8] = include_bytes!("../../../fonts/inter/Inter[opsz,wght].ttf");

/// Sora, variable in weight (`wght`), for titles and big numbers.
/// SIL OFL 1.1, `packages/fonts/sora/OFL.txt`.
pub const SORA: &[u8] = include_bytes!("../../../fonts/sora/Sora[wght].ttf");

/// The licence text of Nodalia Arco, to show in an app's licences.
pub const ARCO_LICENCE: &str = include_str!("../../../fonts/nodalia-arco/OFL.txt");

/// The licence text of Inter, to show in an app's licences.
pub const INTER_LICENCE: &str = include_str!("../../../fonts/inter/OFL.txt");

/// The licence text of Sora, to show in an app's licences.
pub const SORA_LICENCE: &str = include_str!("../../../fonts/sora/OFL.txt");

/// The weights NDL draws text in, as values of the `wght` axis.
pub mod weight {
    /// Body text.
    pub const REGULAR: f32 = 400.0;
    /// Tool labels, tabs, the selected row.
    pub const MEDIUM: f32 = 500.0;
    /// Panel and dialog titles, group headings.
    pub const SEMIBOLD: f32 = 600.0;
    /// Page titles.
    pub const BOLD: f32 = 700.0;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A TrueType file starts with the version 1.0 tag; these are the variable fonts, not a page
    /// of an error message or an empty file.
    fn is_truetype(bytes: &[u8]) -> bool {
        bytes.starts_with(&[0, 1, 0, 0])
    }

    /// Whether the font has a variation table (`fvar`) naming the `wght` axis.
    fn has_weight_axis(bytes: &[u8]) -> bool {
        let tables = u16::from_be_bytes([
            bytes.get(4).copied().unwrap_or(0),
            bytes.get(5).copied().unwrap_or(0),
        ]) as usize;
        (0..tables).any(|i| {
            let at = 12 + i * 16;
            let Some(record) = bytes.get(at..at + 16) else {
                return false;
            };
            if record.get(..4) != Some(b"fvar") {
                return false;
            }
            let offset =
                u32::from_be_bytes([record[8], record[9], record[10], record[11]]) as usize;
            bytes
                .get(offset..)
                .is_some_and(|table| table.windows(4).take(64).any(|w| w == b"wght"))
        })
    }

    #[test]
    fn the_fonts_are_the_variable_truetype_files() {
        assert!(is_truetype(INTER));
        assert!(is_truetype(SORA));
        assert!(has_weight_axis(INTER), "Inter has no wght axis");
        assert!(has_weight_axis(SORA), "Sora has no wght axis");
    }

    #[test]
    fn arco_has_one_file_per_weight() {
        for (bytes, name) in [
            (ARCO_REGULAR, "NodaliaArco-Regular"),
            (ARCO_MEDIUM, "NodaliaArco-Medium"),
            (ARCO_SEMIBOLD, "NodaliaArco-SemiBold"),
            (ARCO_BOLD, "NodaliaArco-Bold"),
        ] {
            assert!(is_truetype(bytes), "{name}");
            let wide: Vec<u8> = name.encode_utf16().flat_map(u16::to_be_bytes).collect();
            assert!(bytes.windows(wide.len()).any(|w| w == wide), "{name}");
        }
    }

    #[test]
    fn the_licences_travel_with_the_fonts() {
        assert!(ARCO_LICENCE.contains("SIL OPEN FONT LICENSE"));
        assert!(INTER_LICENCE.contains("SIL OPEN FONT LICENSE"));
        assert!(SORA_LICENCE.contains("SIL OPEN FONT LICENSE"));
    }

    #[test]
    fn the_weights_rise() {
        let w = [
            weight::REGULAR,
            weight::MEDIUM,
            weight::SEMIBOLD,
            weight::BOLD,
        ];
        assert!(w.windows(2).all(|p| p[0] < p[1]));
    }
}
