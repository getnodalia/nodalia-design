use super::{weight, EMOJI_NAME};
use epaint::text::{FontData, FontDefinitions, FontFamily};
use std::sync::Arc;

const EMOJI: &[u8] =
    include_bytes!("../../../gtk/crate/fonts/nodalia-emoji/NodaliaEmoji-Regular.ttf");

/// Puts Nodalia Emoji behind the text fonts and ahead of any other emoji face, and adds the
/// [`EMOJI_NAME`] family for pickers. `install!` does it already; call it after placing the UI faces
/// by hand. Families the person chose are left alone.
pub fn install_emoji(defs: &mut FontDefinitions) {
    defs.font_data.insert(
        EMOJI_NAME.to_owned(),
        Arc::new(FontData::from_static(EMOJI)),
    );
    for (family, stack) in &mut defs.families {
        if let FontFamily::Name(name) = family {
            if weight(name.as_ref()).is_none() {
                continue;
            }
        }
        stack.retain(|name| name != EMOJI_NAME);
        let at = stack
            .iter()
            .position(|name| {
                matches!(
                    name.as_str(),
                    "NotoEmoji-Regular"
                        | "emoji-icon-font"
                        | "Noto Color Emoji"
                        | "Apple Color Emoji"
                        | "Segoe UI Emoji"
                )
            })
            .unwrap_or(stack.len());
        stack.insert(at, EMOJI_NAME.to_owned());
    }
    let mut picker = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    picker.retain(|name| name != EMOJI_NAME);
    picker.insert(0, EMOJI_NAME.to_owned());
    defs.families
        .insert(FontFamily::Name(EMOJI_NAME.into()), picker);
}

#[cfg(test)]
mod tests {
    use super::*;
    use epaint::text as gui;

    #[test]
    fn keeps_text_and_documents_separate_from_color_pickers() {
        let mut defs = FontDefinitions::empty();
        let body = FontFamily::Proportional;
        let document = FontFamily::Name("document".into());
        defs.families.insert(document.clone(), vec!["paper".into()]);
        defs.families.insert(
            body.clone(),
            vec!["text".into(), "NotoEmoji-Regular".into()],
        );
        crate::install!(gui, defs, TECHNICAL);
        crate::install!(gui, defs, TECHNICAL);
        assert_eq!(defs.families[&document], ["paper"]);
        assert_eq!(
            defs.families[&body],
            [
                "Nodalia-UI-Regular",
                "Nodalia-UI-Korean",
                "Nodalia-UI-Arabic",
                "Nodalia-UI-Armenian",
                "text",
                EMOJI_NAME,
                "NotoEmoji-Regular"
            ]
        );
        assert_eq!(
            defs.families[&FontFamily::Name(EMOJI_NAME.into())][0],
            EMOJI_NAME
        );
        assert!(EMOJI.windows(4).any(|p| p == b"COLR"));
        assert!(EMOJI.windows(4).any(|p| p == b"GSUB"));
        assert!(crate::UNICODE_NOTICE.contains("UNICODE LICENSE"));
    }
}
