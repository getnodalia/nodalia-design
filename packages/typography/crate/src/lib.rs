//! The Nodalia typefaces as font data.
//!
//! NDL uses two families, both under the SIL Open Font License 1.1 (`packages/fonts`): **Inter**
//! for body text and controls and **Sora** for view titles, section titles and big numbers. This
//! crate embeds the unmodified variable fonts so an app does not keep its own copy of them. It
//! has no dependency and draws nothing: the app builds its toolkit's font data from these bytes.
//!
//! With egui, one instance per weight is a copy of the variable font with its `wght` axis set:
//!
//! ```ignore
//! use egui::epaint::text::VariationCoords;
//! let mut data = egui::FontData::from_static(nodalia_typography::INTER);
//! data.tweak.coords = VariationCoords::new([(*b"wght", nodalia_typography::weight::MEDIUM)]);
//! ```
//!
//! Reserved font names apply: use the files as they are.

/// Inter, variable in optical size (`opsz`) and weight (`wght`), for text and controls.
/// SIL OFL 1.1, `packages/fonts/inter/OFL.txt`.
pub const INTER: &[u8] = include_bytes!("../../../fonts/inter/Inter[opsz,wght].ttf");

/// Sora, variable in weight (`wght`), for titles and big numbers.
/// SIL OFL 1.1, `packages/fonts/sora/OFL.txt`.
pub const SORA: &[u8] = include_bytes!("../../../fonts/sora/Sora[wght].ttf");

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
    fn the_licences_travel_with_the_fonts() {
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
