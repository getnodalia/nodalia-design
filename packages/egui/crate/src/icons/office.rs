//! The NDL Office icon style. The tools worth it are composed drawings in several flat colours
//! (`composed`: a clipboard with its sheet, a table with its header, a chart with its bars); the
//! rest are the bold NDL glyph, in the colour of what the tool does or, for typography and
//! paragraph tools, in the theme's ink. Letra, Celdas and Lámina draw their ribbon and menu icons
//! with it so the three read as one suite. No gradients, no glows, no tiles.

use egui::{Color32, Painter, Rect};

use super::{paint, Icon, Style};

/// What a tool does, which sets its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Files and sharing: blue.
    File,
    /// Making something: insert, add, new, shapes, tables, charts: green.
    Insert,
    /// Formatting: fonts, colour, fill, style, themes, layout: purple.
    Format,
    /// Text and paragraph work, alignment, lists: blue-grey.
    Text,
    /// Review and data work: comments, spelling, sort, filter, formulas: orange.
    Review,
    /// Looking: view, zoom, slide show, media: teal.
    View,
    /// Removing: delete, clear, remove: red.
    Remove,
    /// Everything else: the ink colour of the theme, with a neutral tile.
    Neutral,
}

impl Kind {
    /// The kind of tool for NDL icon `icon`, from its name and its group.
    pub fn of(icon: &Icon) -> Kind {
        let n = icon.name;
        let has = |keys: &[&str]| keys.iter().any(|k| n.contains(k));
        if has(&[
            "chevron",
            "arrow",
            "caret",
            "close",
            "more",
            "menu",
            "dropdown",
            "expand",
            "collapse",
            "check",
            "dots",
            "bold",
            "italic",
            "underline",
            "strike",
            "subscript",
            "superscript",
            "align",
            "indent",
            "outdent",
            "justify",
            "bullets",
            "numbering",
            "multilevel",
            "line-spacing",
            "pilcrow",
            "paragraph",
            "font-grow",
            "font-shrink",
            "change-case",
            "undo",
            "redo",
        ]) {
            Kind::Neutral
        } else if has(&["delete", "remove", "clear", "erase", "trash", "cut"]) {
            Kind::Remove
        } else if has(&[
            "paste",
            "clipboard",
            "copy",
            "save",
            "open",
            "print",
            "export",
            "import",
            "share",
            "download",
            "upload",
            "file",
            "folder",
            "send",
            "mail",
        ]) {
            Kind::File
        } else if has(&[
            "insert", "add", "new", "plus", "table", "chart", "shape", "image", "picture", "link",
            "smart", "symbol", "equation", "object",
        ]) {
            Kind::Insert
        } else if has(&[
            "font",
            "color",
            "colour",
            "fill",
            "paint",
            "theme",
            "style",
            "brush",
            "highlight",
            "border",
            "shade",
            "effect",
            "bold",
            "italic",
            "underline",
            "strike",
            "sub",
            "super",
            "format",
            "margin",
            "orientation",
            "size",
            "background",
        ]) {
            Kind::Format
        } else if has(&[
            "align",
            "indent",
            "list",
            "bullet",
            "number",
            "paragraph",
            "spacing",
            "wrap",
            "text",
            "line-",
            "column",
        ]) {
            Kind::Text
        } else if has(&[
            "comment",
            "review",
            "spell",
            "track",
            "accept",
            "reject",
            "proof",
            "sort",
            "filter",
            "formula",
            "function",
            "sum",
            "data",
            "validate",
            "find",
            "search",
            "replace",
            "translate",
            "thesaurus",
            "count",
        ]) {
            Kind::Review
        } else if has(&[
            "view", "zoom", "show", "play", "present", "preview", "grid", "ruler", "window",
            "layout", "focus", "full", "video", "audio", "media",
        ]) {
            Kind::View
        } else {
            match icon.group {
                "files" | "mail" | "document" => Kind::File,
                "sheet" | "data" => Kind::Review,
                "slides" | "media" | "view" => Kind::View,
                "text" => Kind::Text,
                _ => Kind::Neutral,
            }
        }
    }

    /// The colour of this kind on a light or dark surface: the same hues the Office apps use for
    /// their accents, a shade deeper on light so a glyph keeps its contrast on the tile.
    pub fn color(self, dark: bool) -> Option<Color32> {
        let (l, d) = match self {
            Kind::File => ((0x25, 0x63, 0xC9), (0x6C, 0xA2, 0xF5)),
            Kind::Insert => ((0x1E, 0x8A, 0x5B), (0x4C, 0xC3, 0x8D)),
            Kind::Format => ((0x7B, 0x4C, 0xC8), (0xB1, 0x8C, 0xF0)),
            Kind::Text => ((0x3F, 0x5B, 0x8F), (0x8F, 0xAA, 0xD8)),
            Kind::Review => ((0xD2, 0x5A, 0x12), (0xF5, 0x91, 0x4F)),
            Kind::View => ((0x0F, 0x86, 0x9A), (0x4F, 0xC4, 0xD6)),
            Kind::Remove => ((0xC4, 0x31, 0x5E), (0xF2, 0x6F, 0x95)),
            Kind::Neutral => return None,
        };
        let (r, g, b) = if dark { d } else { l };
        Some(Color32::from_rgb(r, g, b))
    }
}

/// Paints `icon` into the square `rect` in the NDL Office style: its composed drawing when it
/// has one, else the bold glyph in the tool's colour. `ink` is the theme's icon colour, used for
/// outlines, for neutral tools, for glyphs too small to colour, and when `enabled` is false or
/// `ink` is translucent (a disabled tool is the plain glyph in the ink it was given, made opaque). The theme
/// (light or dark) is read from the painter's context. False when the icon cannot be drawn.
pub fn paint_office(p: &Painter, rect: Rect, icon: &Icon, ink: Color32, enabled: bool) -> bool {
    let dark = p.ctx().global_style().visuals.dark_mode;
    let side = rect.width().min(rect.height());
    if !enabled {
        // Opaque, so crossing strokes do not darken and edges stay sharp.
        let ink = crate::office_chrome::opaque_on_ribbon(p, ink);
        return paint(p, rect, icon, Style::bold(ink));
    }
    let plain = ink.a() < 255 || side < 12.0;
    if plain {
        return paint(p, rect, icon, Style::bold(ink));
    }
    if super::composed::paint_composed(p, rect, icon.name, ink, dark) {
        return true;
    }
    let color = Kind::of(icon).color(dark).unwrap_or(ink);
    paint(p, rect, icon, Style::bold(color))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icons::get;

    #[test]
    fn kinds_follow_what_a_tool_does() {
        let kind = |n: &str| Kind::of(get(n).unwrap_or_else(|| panic!("no icon {n}")));
        assert_eq!(kind("save"), Kind::File);
        assert_eq!(kind("table"), Kind::Insert);
        assert_eq!(kind("bold"), Kind::Neutral);
        assert_eq!(kind("fill"), Kind::Format);
        assert_eq!(kind("align-left"), Kind::Neutral);
        assert_eq!(kind("wrap-text"), Kind::Text);
        assert_eq!(kind("delete"), Kind::Remove);
    }

    #[test]
    fn every_icon_has_a_kind_and_colours_differ_between_themes() {
        for icon in super::super::all() {
            let k = Kind::of(icon);
            assert_eq!(k.color(false).is_some(), k.color(true).is_some());
            if let (Some(a), Some(b)) = (k.color(false), k.color(true)) {
                assert_ne!(a, b);
            }
        }
    }
}
