//! NDL Office's composed icons: the tools worth more than one colour (a clipboard with its sheet,
//! a table with its header, a chart with its bars) drawn as flat layers on the 24 grid. Each
//! layer is a few SVG elements in one colour role; the roles have a light and a dark value.
//! The drawings are Nodalia's own: the NDL glyph of the tool with its parts filled and coloured,
//! no gradients, no glows, no shadows.

use egui::{Color32, Painter, Rect};

use super::{paint, Icon, Style};

/// The colour of a layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    /// The theme's icon ink: outlines and structure.
    Ink,
    /// A sheet: white on light, a raised grey on dark, so ink lines on it stay readable.
    Paper,
    /// Always light: a label on a coloured body.
    White,
    Blue,
    Green,
    Orange,
    Red,
    Purple,
    Teal,
    Yellow,
    /// Board, wood: a clipboard.
    Tan,
    /// Metal, plastic: a printer body.
    Steel,
    /// The colour the caller gives: what a drawing pen draws with ([`paint_tinted`]).
    Tint(Color32),
}

impl Role {
    fn color(self, ink: Color32, dark: bool) -> Color32 {
        let (l, d) = match self {
            Role::Ink => return ink,
            Role::Tint(c) => return c,
            Role::Paper => (0xFF_FFFF, 0x30_3644),
            Role::White => (0xFF_FFFF, 0xEE_F1F6),
            Role::Blue => (0x2F_6FD6, 0x6F_A8F7),
            Role::Green => (0x1F_9D63, 0x4C_C38D),
            Role::Orange => (0xE8_730C, 0xF5_9A52),
            Role::Red => (0xD8_344F, 0xF2_7088),
            Role::Purple => (0x7B_4CC8, 0xB1_8CF0),
            Role::Teal => (0x0F_869A, 0x4F_C4D6),
            Role::Yellow => (0xF5_B400, 0xF7_C948),
            Role::Tan => (0xC9_9A5B, 0xC9_A06A),
            Role::Steel => (0x8A_93A6, 0x9A_A3B5),
        };
        let v: u32 = if dark { d } else { l };
        Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }
}

type Layer = (Role, &'static [&'static str]);

use Role::{Blue, Green, Ink, Orange, Paper, Purple, Red, Steel, Tan, Teal, White, Yellow};

/// The composed icons by NDL name, sorted by name.
#[rustfmt::skip]
static COMPOSED: &[(&str, &[Layer])] = &[
    ("accessibility", &[
        (Blue, &[r#"<circle cx="12" cy="12" r="8.75" fill="1" stroke="none"/>"#]),
        (White, &[r#"<circle cx="12" cy="7.6" r="1.5" fill="1" stroke="none"/>"#, r#"<path d="M7.75 10.5h8.5M12 10.5v3.25l-2.25 3.75M12 13.75l2.25 3.75"/>"#]),
    ]),
    ("arrange-windows", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="17" height="7.5" rx="1.5" fill="1" stroke="none"/>"#, r#"<rect x="3.5" y="13" width="17" height="7.5" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M3.5 6.5V5A1.5 1.5 0 0 1 5 3.5h14A1.5 1.5 0 0 1 20.5 5v1.5z" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M3.5 16v-1.5A1.5 1.5 0 0 1 5 13h14a1.5 1.5 0 0 1 1.5 1.5V16z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="17" height="7.5" rx="1.5"/>"#, r#"<rect x="3.5" y="13" width="17" height="7.5" rx="1.5"/>"#]),
    ]),
    ("book", &[
        (Paper, &[r#"<path d="M12 6.5C10 5 7.5 4.5 4 4.5V18c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4.5c-3.5 0-6 .5-8 2z" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M12 6.5C10 5 7.5 4.5 4 4.5V18c3.5 0 6 .5 8 2z" fill="1" fill-opacity="0.25" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12 6.5C10 5 7.5 4.5 4 4.5V18c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4.5c-3.5 0-6 .5-8 2z"/>"#, r#"<path d="M12 6.5V20"/>"#]),
    ]),
    ("bookmark", &[
        (Red, &[r#"<path d="M7 4h10a1 1 0 0 1 1 1v15.5l-6-4-6 4V5a1 1 0 0 1 1-1z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M7 4h10a1 1 0 0 1 1 1v15.5l-6-4-6 4V5a1 1 0 0 1 1-1z"/>"#]),
    ]),
    ("borders", &[
        (Paper, &[r#"<rect x="4" y="4" width="16" height="16" fill="1" stroke="none"/>"#]),
        (Steel, &[r#"<path d="M4 4h16v16M4 4v16M12 4v16M4 12h16"/>"#]),
        (Blue, &[r#"<path d="M3.5 20h17"/>"#]),
    ]),
    ("bulb", &[
        (Yellow, &[r#"<path d="M12 3.5a6.25 6.25 0 0 0-3.5 11.4V17h7v-2.1A6.25 6.25 0 0 0 12 3.5z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12 3.5a6.25 6.25 0 0 0-3.5 11.4V17h7v-2.1A6.25 6.25 0 0 0 12 3.5z"/>"#]),
        (Steel, &[r#"<path d="M9.5 20.5h5"/>"#]),
    ]),
    ("calculator", &[
        (Paper, &[r#"<rect x="5" y="3.5" width="14" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Teal, &[r#"<rect x="8" y="6.5" width="8" height="3.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="5" y="3.5" width="14" height="17" rx="1.5"/>"#]),
        (Steel, &[r#"<circle cx="8.75" cy="13.5" r="1.1" fill="1" stroke="none"/>"#, r#"<circle cx="12" cy="13.5" r="1.1" fill="1" stroke="none"/>"#, r#"<circle cx="8.75" cy="17" r="1.1" fill="1" stroke="none"/>"#, r#"<circle cx="12" cy="17" r="1.1" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<circle cx="15.25" cy="13.5" r="1.1" fill="1" stroke="none"/>"#, r#"<circle cx="15.25" cy="17" r="1.1" fill="1" stroke="none"/>"#]),
    ]),
    ("calendar", &[
        (Paper, &[r#"<rect x="4" y="5.5" width="16" height="14.5" rx="1.5" fill="1" stroke="none"/>"#]),
        (Red, &[r#"<path d="M4 10V7A1.5 1.5 0 0 1 5.5 5.5h13A1.5 1.5 0 0 1 20 7v3z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4" y="5.5" width="16" height="14.5" rx="1.5"/>"#, r#"<path d="M8 3.5v4M16 3.5v4"/>"#]),
        (Blue, &[r#"<path d="M8 14h2M14 14h2M8 17h2"/>"#]),
    ]),
    ("cell-format", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<path d="M3.5 9V5A1.5 1.5 0 0 1 5 3.5h14A1.5 1.5 0 0 1 20.5 5v4z" fill="1" fill-opacity="0.85" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5"/>"#, r#"<path d="M3.5 9h17M9 3.5V20.5"/>"#]),
        (Blue, &[r#"<path d="M11.5 15h7M13.5 13l-2 2 2 2M16.5 13l2 2-2 2"/>"#]),
    ]),
    ("chart", &[
        (Blue, &[r#"<rect x="6.5" y="12" width="3.2" height="6.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<rect x="11" y="7" width="3.2" height="11.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<rect x="15.5" y="10" width="3.2" height="8.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M4 4v16h16"/>"#]),
    ]),
    ("chart-bar", &[
        (Blue, &[r#"<rect x="4" y="5.5" width="10" height="3.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<rect x="4" y="10.25" width="15" height="3.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<rect x="4" y="15" width="7.5" height="3.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M4 3.5v17"/>"#]),
    ]),
    ("chart-pie", &[
        (Blue, &[r#"<path d="M12 3.5V12h8.5A8.5 8.5 0 1 1 12 3.5z" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<path d="M12 12v8.5A8.5 8.5 0 0 1 3.5 12z" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M14 2.3A8.5 8.5 0 0 1 21.7 10H14z" fill="1" stroke="none"/>"#]),
    ]),
    ("clock", &[
        (Paper, &[r#"<circle cx="12" cy="12" r="8.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<circle cx="12" cy="12" r="8.5"/>"#]),
        (Red, &[r#"<path d="M12 7.500V12l3 2"/>"#]),
    ]),
    ("columns", &[
        (Paper, &[r#"<rect x="4" y="4.5" width="6.5" height="15" rx="1" fill="1" stroke="none"/>"#, r#"<rect x="13.5" y="4.5" width="6.5" height="15" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4" y="4.5" width="6.5" height="15" rx="1"/>"#, r#"<rect x="13.5" y="4.5" width="6.5" height="15" rx="1"/>"#]),
        (Blue, &[r#"<path d="M6 8h2.500M6 11h2.500M6 14h2.500"/>"#]),
        (Steel, &[r#"<path d="M15.5 8H18M15.5 11H18M15.5 14H18"/>"#]),
    ]),
    ("comment", &[
        (Yellow, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.500h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.500h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z"/>"#]),
    ]),
    ("comment-add", &[
        (Yellow, &[r#"<path d="M12 4.5H5.5A1.5 1.5 0 0 0 4 6v9a1.5 1.5 0 0 0 1.5 1.5h1V20l4.5-3.5h7.5A1.5 1.5 0 0 0 20 15v-3.5H12z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M12 4.5H5.5A1.5 1.5 0 0 0 4 6v9a1.5 1.5 0 0 0 1.5 1.5h1V20l4.5-3.5h7.5A1.5 1.5 0 0 0 20 15v-3.5"/>"#]),
        (Green, &[r#"<path d="M17 3v6.5M13.75 6.25h6.5"/>"#]),
    ]),
    ("comment-delete", &[
        (Yellow, &[r#"<path d="M12 4.5H5.5A1.5 1.5 0 0 0 4 6v9a1.5 1.5 0 0 0 1.5 1.5h1V20l4.5-3.5h7.5A1.5 1.5 0 0 0 20 15v-3.5H12z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M12 4.5H5.5A1.5 1.5 0 0 0 4 6v9a1.5 1.5 0 0 0 1.5 1.5h1V20l4.5-3.5h7.5A1.5 1.5 0 0 0 20 15v-3.5"/>"#]),
        (Red, &[r#"<path d="M14.75 3.75l4.75 4.75M19.5 3.75l-4.75 4.75"/>"#]),
    ]),
    ("comment-next", &[
        (Yellow, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.5h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.5h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z"/>"#]),
        (Blue, &[r#"<path d="M8 10.5h7.5M12.5 7.5l3 3-3 3"/>"#]),
    ]),
    ("comment-previous", &[
        (Yellow, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.5h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M5.5 4.5h13A1.5 1.5 0 0 1 20 6v9a1.5 1.5 0 0 1-1.5 1.5H11L6.5 20v-3.5h-1A1.5 1.5 0 0 1 4 15V6a1.5 1.5 0 0 1 1.5-1.5z"/>"#]),
        (Blue, &[r#"<path d="M16 10.5H8.5M11.5 7.5l-3 3 3 3"/>"#]),
    ]),
    ("comments", &[
        (Paper, &[r#"<path d="M8 4.5h10.5A1.5 1.5 0 0 1 20 6v7H8z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M8 4.5h10.5A1.5 1.5 0 0 1 20 6v7"/>"#]),
        (Yellow, &[r#"<path d="M5.5 8h10A1.5 1.5 0 0 1 17 9.5v6a1.5 1.5 0 0 1-1.5 1.5H10l-3.500 3v-3h-1A1.5 1.5 0 0 1 4 15.5v-6A1.5 1.5 0 0 1 5.5 8z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M5.5 8h10A1.5 1.5 0 0 1 17 9.5v6a1.5 1.5 0 0 1-1.5 1.5H10l-3.500 3v-3h-1A1.5 1.5 0 0 1 4 15.5v-6A1.5 1.5 0 0 1 5.5 8z"/>"#]),
    ]),
    ("compare", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="7" height="14" rx="1.25" fill="1" stroke="none"/>"#, r#"<rect x="13.5" y="5" width="7" height="14" rx="1.25" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="7" height="14" rx="1.25"/>"#, r#"<rect x="13.5" y="5" width="7" height="14" rx="1.25"/>"#]),
        (Red, &[r#"<path d="M5.75 9h2.5M5.75 12h2.5"/>"#]),
        (Green, &[r#"<path d="M15.75 9h2.5M15.75 12h2.5M15.75 15h2.5"/>"#]),
    ]),
    ("conditional-format", &[
        (Paper, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5"/>"#, r#"<path d="M3.5 9.25h17M3.5 14.75h17M9 4v16"/>"#]),
        (Red, &[r#"<rect x="11" y="5.5" width="7.5" height="2.25" rx="0.5" fill="1" stroke="none"/>"#]),
        (Yellow, &[r#"<rect x="11" y="10.9" width="4" height="2.25" rx="0.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<rect x="11" y="16.25" width="5.75" height="2.25" rx="0.5" fill="1" stroke="none"/>"#]),
    ]),
    ("copy", &[
        (Paper, &[r#"<rect x="8" y="4" width="12" height="12" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M8 8V5.5A1.5 1.5 0 0 1 9.5 4h9A1.5 1.5 0 0 1 20 5.5v9a1.5 1.5 0 0 1-1.5 1.5H16"/>"#]),
        (Paper, &[r#"<rect x="4" y="8" width="12" height="12" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<rect x="4" y="8" width="12" height="12" rx="1.5" fill="1" fill-opacity="0.18"/>"#, r#"<path d="M7 12.5h6M7 15.5h4"/>"#]),
    ]),
    ("cut", &[
        (Steel, &[r#"<path d="M8.6 8 20 17.5"/>"#, r#"<path d="M8.6 16 20 6.5"/>"#]),
        (Red, &[r#"<circle cx="6.5" cy="6.5" r="2.5"/>"#, r#"<circle cx="6.5" cy="17.5" r="2.5"/>"#]),
    ]),
    ("data-validation", &[
        (Paper, &[r#"<rect x="3.5" y="4" width="17" height="7" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4" width="17" height="7" rx="1.5"/>"#]),
        (Green, &[r#"<path d="M4 17l2.5 2.5 4.25-4.75"/>"#]),
        (Red, &[r#"<path d="M15 14.75l4.75 4.75M19.75 14.75 15 19.5"/>"#]),
    ]),
    ("delete", &[
        (Red, &[r#"<path d="M6.5 7l.8 12.1a1.5 1.5 0 0 0 1.5 1.4h6.4a1.5 1.5 0 0 0 1.5-1.4L17.5 7z" fill="1" fill-opacity="0.22" stroke="none"/>"#, r#"<path d="M6.5 7l.8 12.1a1.5 1.5 0 0 0 1.5 1.4h6.4a1.5 1.5 0 0 0 1.5-1.4L17.5 7"/>"#, r#"<path d="M10 11v5.5M14 11v5.5"/>"#]),
        (Ink, &[r#"<path d="M4 7h16"/>"#, r#"<path d="M9.5 7V5a1 1 0 0 1 1-1h3a1 1 0 0 1 1 1v2"/>"#]),
    ]),
    ("effect-options", &[
        (Yellow, &[r#"<path d="M10.5 3.5l1.7 4.8L17 10l-4.8 1.7-1.7 4.8-1.7-4.8L4 10l4.8-1.7z" fill="1"/>"#]),
        (Purple, &[r#"<path d="M14 17.5l3 3 3-3"/>"#]),
    ]),
    ("effects", &[
        (Ink, &[r#"<path d="M11.5 4.5H10A2.5 2.5 0 0 0 7.5 7v12.5"/>"#, r#"<path d="M5 10.5h5.5"/>"#]),
        (Purple, &[r#"<path d="M13.5 12l5.5 7.5M19 12l-5.500 7.500"/>"#]),
    ]),
    ("equation", &[
        (Ink, &[r#"<path d="M3.5 13h2.500l2.500 6 4-14.500h8"/>"#]),
        (Purple, &[r#"<path d="M14 9.500l5 6M19 9.500l-5 6"/>"#]),
    ]),
    ("eraser", &[
        (Paper, &[r#"<path d="M9 19.5 4.5 15a1.5 1.5 0 0 1 0-2.100l7.900-7.900a1.5 1.5 0 0 1 2.100 0l5 5a1.5 1.5 0 0 1 0 2.100L12 19.5z" fill="1" stroke="none"/>"#]),
        (Red, &[r#"<path d="M9.5 8.5l6 6L12 19.5H9L4.5 15a1.5 1.5 0 0 1 0-2.100z" fill="1" fill-opacity="0.55" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M9 19.5 4.5 15a1.5 1.5 0 0 1 0-2.100l7.900-7.900a1.5 1.5 0 0 1 2.100 0l5 5a1.5 1.5 0 0 1 0 2.100L12 19.5z"/>"#, r#"<path d="M9 19.5h11"/>"#, r#"<path d="M9.5 8.5l6 6"/>"#]),
    ]),
    ("export", &[
        (Paper, &[r#"<path d="M5.8 4.02L13.77 4.02L17.32 7.57L17.32 19.98L5.8 19.98Z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M5.8 4.02L13.77 4.02L17.32 7.57L17.32 19.98L5.8 19.98Z"/>"#]),
        (Green, &[r#"<path d="M9.34 12.89L16.43 12.89"/>"#, r#"<path d="M21.75 12.89L16.43 17.32L16.43 8.45Z" fill="1" stroke="none"/>"#]),
    ]),
    ("file", &[
        (Paper, &[r#"<path d="M13.5 3h-6A1.5 1.5 0 0 0 6 4.5v15A1.5 1.5 0 0 0 7.5 21h9a1.5 1.5 0 0 0 1.500-1.5v-12z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M13.5 3h-6A1.5 1.5 0 0 0 6 4.5v15A1.5 1.5 0 0 0 7.5 21h9a1.5 1.5 0 0 0 1.500-1.5v-12z"/>"#, r#"<path d="M13.5 3v4.5H18"/>"#]),
        (Blue, &[r#"<path d="M9 12.5h6M9 16h4"/>"#]),
    ]),
    ("fill", &[
        (Paper, &[r#"<path d="M11 4l8 8-6.400 6.400a1.5 1.5 0 0 1-2.100 0l-5.900-5.900a1.5 1.5 0 0 1 0-2.100z" fill="1" stroke="none"/>"#]),
        (Yellow, &[r#"<path d="M4.6 12H19l-6.400 6.400a1.5 1.5 0 0 1-2.100 0z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M11 4l8 8-6.400 6.400a1.5 1.5 0 0 1-2.100 0l-5.900-5.900a1.5 1.5 0 0 1 0-2.100z"/>"#, r#"<path d="M4.6 12H19"/>"#]),
        (Orange, &[r#"<path d="M20.5 16.5s-1.5 1.800-1.5 2.800a1.5 1.5 0 0 0 3 0c0-1-1.5-2.800-1.5-2.800z" fill="1"/>"#]),
    ]),
    ("filter", &[
        (Orange, &[r#"<path d="M4 5h16l-6 7.5V19l-4 1.5v-8z" fill="1" fill-opacity="0.3"/>"#]),
    ]),
    ("fit", &[
        (Ink, &[r#"<path d="M4 8.5v-3A1.5 1.5 0 0 1 5.5 4h3M15.5 4h3A1.5 1.5 0 0 1 20 5.5v3M20 15.5v3a1.5 1.5 0 0 1-1.5 1.5h-3M8.5 20h-3A1.5 1.5 0 0 1 4 18.5v-3"/>"#]),
        (Blue, &[r#"<rect x="8.5" y="8.5" width="7" height="7" rx="1" fill="1"/>"#]),
    ]),
    ("folder", &[
        (Yellow, &[r#"<path d="M3.5 18.5v-12A1.5 1.5 0 0 1 5 5h4l2 2.5h8A1.5 1.5 0 0 1 20.5 9v9.500A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.500-1.5z" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M3.5 18.5v-12A1.5 1.5 0 0 1 5 5h4l2 2.5h8A1.5 1.5 0 0 1 20.5 9v9.500A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.500-1.5z"/>"#]),
    ]),
    ("footer", &[
        (Paper, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M4.5 15h15v4.5a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1"/>"#]),
        (Steel, &[r#"<path d="M8 7.5h8M8 11h8"/>"#]),
    ]),
    ("format-as-table", &[
        (Paper, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M3.5 9V5.5A1.5 1.5 0 0 1 5 4h14a1.5 1.5 0 0 1 1.5 1.5V9z" fill="1" stroke="none"/>"#, r#"<path d="M3.5 14.5h17V18.500A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.500-1.5z" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5"/>"#, r#"<path d="M3.5 9h17M3.5 14.5h17M9.5 9v11M15 9v11"/>"#]),
    ]),
    ("format-painter", &[
        (Yellow, &[r#"<rect x="4" y="4" width="12" height="5" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4" y="4" width="12" height="5" rx="1"/>"#, r#"<path d="M16 6.5h2.5a1 1 0 0 1 1 1v3a1 1 0 0 1-1 1H11v3"/>"#]),
        (Blue, &[r#"<rect x="9.5" y="14.5" width="3" height="6" rx="1" fill="1"/>"#]),
    ]),
    ("freeze-panes", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M5 3.5h14A1.5 1.5 0 0 1 20.5 5v4h-17V5A1.5 1.5 0 0 1 5 3.5z" fill="1" fill-opacity="0.7" stroke="none"/>"#, r#"<path d="M3.5 9H9v11.5H5A1.5 1.5 0 0 1 3.5 19z" fill="1" fill-opacity="0.7" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5"/>"#, r#"<path d="M3.5 9h17M9 3.5v17"/>"#]),
    ]),
    ("function", &[
        (Ink, &[r#"<path d="M11.5 4h-1.250A2.250 2.250 0 0 0 8 6.250v11.500A2.250 2.250 0 0 1 5.750 20H5"/>"#, r#"<path d="M5 10h6"/>"#]),
        (Green, &[r#"<path d="M13 10.500l6 7M19 10.500l-6 7"/>"#]),
    ]),
    ("globe", &[
        (Blue, &[r#"<circle cx="12" cy="12" r="8.5" fill="1" fill-opacity="0.25" stroke="none"/>"#]),
        (Green, &[r#"<path d="M12 3.5c2.5 2.3 3.8 5.2 3.8 8.5s-1.3 6.2-3.8 8.5c-2.5-2.3-3.8-5.2-3.8-8.5S9.5 5.8 12 3.5zM3.5 12h17"/>"#]),
        (Blue, &[r#"<circle cx="12" cy="12" r="8.5"/>"#]),
    ]),
    ("graphic-styles", &[
        (Blue, &[r#"<rect x="4" y="4" width="6" height="6" rx="1.25" fill="1"/>"#]),
        (Orange, &[r#"<circle cx="17" cy="7" r="3" fill="1"/>"#]),
        (Green, &[r#"<circle cx="7" cy="17" r="3" fill="1"/>"#]),
        (Purple, &[r#"<rect x="14" y="14" width="6" height="6" rx="1.25" fill="1"/>"#]),
    ]),
    ("grayscale", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Steel, &[r#"<path d="M9.5 5h5v14h-5z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M14.5 5H19a1.5 1.5 0 0 1 1.5 1.5v11A1.5 1.5 0 0 1 19 19h-4.5z" fill="1" stroke="none"/>"#, r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#]),
    ]),
    ("gridlines", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Teal, &[r#"<path d="M9.25 3.5v17M14.75 3.5v17M3.5 9.25h17M3.5 14.75h17" stroke-dasharray="1.5 2"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5"/>"#]),
    ]),
    ("group", &[
        (Blue, &[r#"<rect x="4" y="4" width="9" height="9" rx="1" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4" y="4" width="9" height="9" rx="1"/>"#]),
        (Orange, &[r#"<rect x="11" y="11" width="9" height="9" rx="1" fill="1"/>"#]),
    ]),
    ("grow-font", &[
        (Ink, &[r#"<path d="M3 19.5 8.5 5l5.5 14.5M4.9 14.5h7.2"/>"#]),
        (Blue, &[r#"<path d="M15.5 9.5 18.25 5.5 21 9.5z" fill="1"/>"#]),
    ]),
    ("handout-master", &[
        (Paper, &[r#"<rect x="5" y="3" width="14" height="18" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="5" y="3" width="14" height="18" rx="1.5"/>"#]),
        (Blue, &[r#"<rect x="7.75" y="6" width="3" height="4" rx="0.5" fill="1"/>"#, r#"<rect x="13.25" y="6" width="3" height="4" rx="0.5" fill="1"/>"#, r#"<rect x="7.75" y="13.5" width="3" height="4" rx="0.5" fill="1"/>"#, r#"<rect x="13.25" y="13.5" width="3" height="4" rx="0.5" fill="1"/>"#]),
    ]),
    ("header", &[
        (Paper, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M5.5 3.5h13a1 1 0 0 1 1 1V9h-15V4.5a1 1 0 0 1 1-1z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1"/>"#]),
        (Steel, &[r#"<path d="M8 13h8M8 16.5h8"/>"#]),
    ]),
    ("header-footer", &[
        (Paper, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M5.5 3.5h13a1 1 0 0 1 1 1V8h-15V4.5a1 1 0 0 1 1-1zM4.5 16h15v3.5a1 1 0 0 1-1 1h-13a1 1 0 0 1-1-1z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1"/>"#]),
        (Steel, &[r#"<path d="M8 12h8"/>"#]),
    ]),
    ("highlight", &[
        (Yellow, &[r#"<path d="M14.5 4.5l5 5L11 18H6v-5z" fill="1" stroke="none"/>"#, r#"<path d="M4 21h8"/>"#]),
        (Ink, &[r#"<path d="M14.5 4.5l5 5L11 18H6v-5z"/>"#]),
    ]),
    ("histogram", &[
        (Blue, &[r#"<rect x="5" y="12" width="3.5" height="7" rx="0.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<rect x="10.25" y="5" width="3.5" height="14" rx="0.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<rect x="15.5" y="8.5" width="3.5" height="10.5" rx="0.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M3.5 20.5h17"/>"#]),
    ]),
    ("history", &[
        (Blue, &[r#"<path d="M4.25 13.5A8 8 0 1 0 6.3 6.4"/>"#, r#"<path d="M3.5 4.5v4h4"/>"#]),
        (Ink, &[r#"<path d="M12 8v4l2.5 2"/>"#]),
    ]),
    ("image", &[
        (Blue, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" fill-opacity="0.28" stroke="none"/>"#]),
        (Green, &[r#"<path d="M3.5 16 8 12l4 3.5 3-2.5 5.5 4.5V17.500A1.5 1.5 0 0 1 19 19H5a1.5 1.5 0 0 1-1.500-1.5z" fill="1" stroke="none"/>"#]),
        (Yellow, &[r#"<circle cx="8.5" cy="9.5" r="1.7" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#]),
    ]),
    ("index", &[
        (Paper, &[r#"<path d="M5 18V5a1.5 1.5 0 0 1 1.5-1.5H17v16H6.5A1.5 1.5 0 0 1 5 18z" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M17 5.5h2.5V9H17z" fill="1"/>"#]),
        (Green, &[r#"<path d="M17 11.5h2.5V15H17z" fill="1"/>"#]),
        (Ink, &[r#"<path d="M5 18V5a1.5 1.5 0 0 1 1.5-1.5H17v16H6.5A1.5 1.5 0 0 1 5 18z"/>"#]),
        (Steel, &[r#"<path d="M8.5 8h5M8.5 11.5h5M8.5 15h3"/>"#]),
    ]),
    ("insert-icon", &[
        (Orange, &[r#"<circle cx="8" cy="8" r="3.5" fill="1"/>"#]),
        (Blue, &[r#"<rect x="13.5" y="5" width="6" height="6" rx="1" fill="1"/>"#]),
        (Green, &[r#"<path d="M8 14l3.5 6h-7z" fill="1"/>"#]),
        (Yellow, &[r#"<path d="M16.5 13.5l.9 2.1 2.1.3-1.6 1.5.4 2.2-1.8-1.1-1.8 1.1.4-2.2-1.6-1.5 2.1-.3z" fill="1"/>"#]),
    ]),
    ("layers", &[
        (Steel, &[r#"<path d="M3 17L12 13L21 17L12 21Z" fill="1" fill-opacity="0.45"/>"#]),
        (Blue, &[r#"<path d="M3 12L12 8L21 12L12 16Z" fill="1" fill-opacity="0.6"/>"#]),
        (Orange, &[r#"<path d="M3 7L12 3L21 7L12 11Z" fill="1"/>"#]),
    ]),
    ("layout", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M3.5 9.5V6A1.5 1.5 0 0 1 5 4.5h14A1.5 1.5 0 0 1 20.5 6v3.500z" fill="1" fill-opacity="0.85" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/>"#, r#"<path d="M3.5 9.5h17M10 9.5v10"/>"#]),
    ]),
    ("link", &[
        (Blue, &[r#"<path d="M10 14a4 4 0 0 0 5.700 0l3-3a4 4 0 0 0-5.700-5.700l-1 1"/>"#]),
        (Teal, &[r#"<path d="M14 10a4 4 0 0 0-5.700 0l-3 3a4 4 0 0 0 5.700 5.700l1-1"/>"#]),
    ]),
    ("lock", &[
        (Steel, &[r#"<path d="M8 11V8a4 4 0 0 1 8 0v3"/>"#]),
        (Yellow, &[r#"<rect x="5" y="11" width="14" height="9.5" rx="1.5" fill="1"/>"#]),
    ]),
    ("macro", &[
        (Paper, &[r#"<path d="M14 3.5H6.5A1.5 1.5 0 0 0 5 5v14a1.5 1.5 0 0 0 1.5 1.5h11A1.5 1.5 0 0 0 19 19V8.5z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M14 3.5H6.5A1.5 1.5 0 0 0 5 5v14a1.5 1.5 0 0 0 1.5 1.5h11A1.5 1.5 0 0 0 19 19V8.5z"/>"#, r#"<path d="M14 3.5v5h5"/>"#]),
        (Green, &[r#"<path d="M9.75 11v6.5l5.5-3.25z" fill="1"/>"#]),
    ]),
    ("mail", &[
        (Paper, &[r#"<rect x="3.5" y="5.5" width="17" height="13" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5.5" width="17" height="13" rx="1.5"/>"#]),
        (Blue, &[r#"<path d="M4 7l8 6.5L20 7"/>"#]),
    ]),
    ("merge-cells", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#, r#"<path d="M12 5v3M12 16v3"/>"#]),
        (Blue, &[r#"<path d="M7 12h10"/>"#, r#"<path d="M9 10l-2 2 2 2M15 10l2 2-2 2"/>"#]),
    ]),
    ("microphone", &[
        (Red, &[r#"<rect x="9" y="3.5" width="6" height="10.5" rx="3" fill="1"/>"#]),
        (Ink, &[r#"<path d="M5.500 11a6.500 6.500 0 0 0 13 0"/>"#, r#"<path d="M12 17.500v3"/>"#]),
    ]),
    ("moon", &[
        (Yellow, &[r#"<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M20 14.5A8.5 8.5 0 0 1 9.5 4 8.5 8.5 0 1 0 20 14.5z"/>"#]),
    ]),
    ("music", &[
        (Ink, &[r#"<path d="M10 17.500V6l10-2v11.500"/>"#]),
        (Purple, &[r#"<circle cx="7.5" cy="17.5" r="2.5" fill="1"/>"#, r#"<circle cx="17.5" cy="15.5" r="2.5" fill="1"/>"#]),
    ]),
    ("new", &[
        (Paper, &[r#"<path d="M13.5 3h-6A1.5 1.5 0 0 0 6 4.5v15A1.5 1.5 0 0 0 7.5 21h9a1.5 1.5 0 0 0 1.500-1.5v-12z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M13.5 3h-6A1.5 1.5 0 0 0 6 4.5v15A1.5 1.5 0 0 0 7.5 21h9a1.5 1.5 0 0 0 1.500-1.5v-12z"/>"#, r#"<path d="M13.5 3v4.5H18"/>"#]),
        (Green, &[r#"<path d="M12 11.5v6M9 14.5h6"/>"#]),
    ]),
    ("new-slide", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M6.500 8.5h7"/>"#]),
        (Ink, &[r#"<path d="M12.5 19H5a1.5 1.5 0 0 1-1.500-1.5v-11A1.5 1.5 0 0 1 5 5h14a1.5 1.5 0 0 1 1.5 1.500v6"/>"#]),
        (Green, &[r#"<path d="M17.5 14.5v6M14.5 17.5h6"/>"#]),
    ]),
    ("notes-master", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="13" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<rect x="6.5" y="7.5" width="7" height="4.5" rx="0.75" fill="1"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="13" height="17" rx="1.5"/>"#, r#"<path d="M7.5 4.5V4A1.5 1.5 0 0 1 9 2.5h9.5A1.5 1.5 0 0 1 20 4v14a1.5 1.5 0 0 1-1.5 1.5h-2"/>"#, r#"<path d="M6.5 15h7M6.5 18h4.5"/>"#]),
    ]),
    ("notes-pane", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="1" stroke="none"/>"#]),
        (Yellow, &[r#"<path d="M3.5 14h17v4A1.5 1.5 0 0 1 19 19.5H5A1.5 1.5 0 0 1 3.5 18z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/>"#, r#"<path d="M3.5 14h17"/>"#]),
    ]),
    ("open", &[
        (Yellow, &[r#"<path d="M3.5 18.5v-12A1.5 1.5 0 0 1 5 5h4l2 2.5h8A1.5 1.5 0 0 1 20.5 9v9.500A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.500-1.5z" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M3.5 18.5v-12A1.5 1.5 0 0 1 5 5h4l2 2.5h8A1.5 1.5 0 0 1 20.5 9v9.500A1.5 1.5 0 0 1 19 20H5a1.5 1.5 0 0 1-1.500-1.5z"/>"#, r#"<path d="M3.5 11h17"/>"#]),
    ]),
    ("orientation", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="9" height="12" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="9" height="12" rx="1"/>"#]),
        (Blue, &[r#"<rect x="7.5" y="12" width="13" height="8.5" rx="1" fill="1"/>"#]),
    ]),
    ("page-color", &[
        (Paper, &[r#"<path d="M14 20.500H6a1 1 0 0 1-1-1v-15a1 1 0 0 1 1-1h8.500L19 8v12.500z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M14 20.500H6a1 1 0 0 1-1-1v-15a1 1 0 0 1 1-1h8.500L19 8v4"/>"#, r#"<path d="M14.500 3.500V8H19"/>"#]),
        (Teal, &[r#"<path d="M18 14.500s-2.500 2.750-2.500 4.250a2.500 2.500 0 0 0 5 0c0-1.500-2.500-4.250-2.500-4.250z" fill="1"/>"#]),
    ]),
    ("page-number", &[
        (Paper, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="4.5" y="3.5" width="15" height="17" rx="1"/>"#]),
        (Blue, &[r#"<path d="M10 10.5l2.5-2v8M10 16.5h5"/>"#]),
    ]),
    ("palette", &[
        (Paper, &[r#"<path d="M12 3.5a8.5 8.5 0 1 0 0 17c1.200 0 2-.800 2-1.800 0-.500-.200-.900-.500-1.300-.300-.300-.500-.800-.500-1.200 0-1 .800-1.700 1.800-1.700H17a3.5 3.5 0 0 0 3.500-3.500c0-4.100-3.800-7.500-8.500-7.500z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12 3.5a8.5 8.5 0 1 0 0 17c1.200 0 2-.800 2-1.800 0-.500-.200-.900-.500-1.300-.300-.300-.500-.800-.500-1.200 0-1 .800-1.700 1.800-1.700H17a3.5 3.5 0 0 0 3.500-3.500c0-4.100-3.800-7.500-8.500-7.500z"/>"#]),
        (Red, &[r#"<circle cx="7.5" cy="11.5" r="1.4" fill="1" stroke="none"/>"#]),
        (Yellow, &[r#"<circle cx="10" cy="7.5" r="1.4" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<circle cx="14.5" cy="7.5" r="1.4" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<circle cx="8.5" cy="15.5" r="1.4" fill="1" stroke="none"/>"#]),
    ]),
    ("paste", &[
        (Tan, &[r#"<path d="M6.5 5h11A1.5 1.5 0 0 1 19 6.5v13a1.5 1.5 0 0 1-1.500 1.500h-11A1.5 1.5 0 0 1 5 19.5v-13A1.5 1.5 0 0 1 6.500 5z" fill="1" stroke="none"/>"#]),
        (Paper, &[r#"<rect x="7.5" y="8.5" width="9" height="10" rx="0.75" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M9 5H6.5A1.5 1.5 0 0 0 5 6.5v13A1.5 1.5 0 0 0 6.5 21h11a1.5 1.5 0 0 0 1.500-1.5v-13A1.5 1.5 0 0 0 17.5 5H15"/>"#]),
        (Steel, &[r#"<rect x="9" y="3" width="6" height="4" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="9" y="3" width="6" height="4" rx="1"/>"#]),
        (Blue, &[r#"<path d="M9.500 12h5M9.500 15.500h3"/>"#]),
    ]),
    ("pen", &[
        (Blue, &[r#"<path d="M12 3.5l5 9-2.500 6h-5L7 12.5z" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12 3.5l5 9-2.500 6h-5L7 12.5z"/>"#, r#"<path d="M12 3.5v8.5"/>"#, r#"<circle cx="12" cy="13.5" r="1.5"/>"#]),
        (Blue, &[r#"<path d="M8.5 21h7"/>"#]),
    ]),
    ("pencil", &[
        (Yellow, &[r#"<path d="M15.5 4.6a2.12 2.12 0 0 1 3 3L8 18l-4 1.5L5.5 15.5z" fill="1" stroke="none"/>"#]),
        (Red, &[r#"<path d="M15.5 4.6a2.12 2.12 0 0 1 3 3l-2 2-3-3z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M15.5 4.6a2.12 2.12 0 0 1 3 3L8 18l-4 1.5L5.5 15.5z"/>"#, r#"<path d="M13.5 6.5l3 3"/>"#]),
    ]),
    ("pivot-table", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<path d="M3.5 8V5A1.5 1.5 0 0 1 5 3.5h14A1.5 1.5 0 0 1 20.5 5v3z" fill="1" fill-opacity="0.85" stroke="none"/>"#, r#"<path d="M3.5 8H8v12.500H5A1.5 1.5 0 0 1 3.500 19z" fill="1" fill-opacity="0.35" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="17" height="17" rx="1.5"/>"#, r#"<path d="M3.5 8h17M8 3.5v17"/>"#]),
        (Orange, &[r#"<path d="M11.5 11.5v2.500a3.5 3.5 0 0 0 3.500 3.500h2.500"/>"#, r#"<path d="M10 13l1.500-1.500L13 13M16 16l1.500 1.500L16 19"/>"#]),
    ]),
    ("present", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="12" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="12" rx="1.5"/>"#, r#"<path d="M12 16.500V20M8 20h8"/>"#]),
        (Orange, &[r#"<path d="M10.5 8v5l4-2.500z" fill="1"/>"#]),
    ]),
    ("print", &[
        (Paper, &[r#"<path d="M7 8V4h10v4z" fill="1" stroke="none"/>"#]),
        (Steel, &[r#"<path d="M5 8h14a1.5 1.5 0 0 1 1.500 1.500V15a1.5 1.5 0 0 1-1.500 1.500H5A1.5 1.5 0 0 1 3.500 15V9.500A1.5 1.5 0 0 1 5 8z" fill="1" fill-opacity="0.55" stroke="none"/>"#]),
        (Paper, &[r#"<rect x="7" y="13.5" width="10" height="7" rx="0.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M7 8V4h10v4"/>"#, r#"<path d="M7 16.5H5A1.5 1.5 0 0 1 3.5 15V9.5A1.5 1.5 0 0 1 5 8h14a1.5 1.5 0 0 1 1.500 1.500V15a1.5 1.5 0 0 1-1.500 1.500h-2"/>"#, r#"<rect x="7" y="13.5" width="10" height="7" rx="0.5"/>"#]),
        (Green, &[r#"<circle cx="17.25" cy="10.75" r="0.9" fill="1" stroke="none"/>"#]),
    ]),
    ("rearrange", &[
        (Blue, &[r#"<rect x="4" y="4" width="6" height="6" rx="1" fill="1"/>"#]),
        (Orange, &[r#"<rect x="14" y="14" width="6" height="6" rx="1" fill="1"/>"#]),
        (Ink, &[r#"<path d="M13.500 7h3.500a2.500 2.500 0 0 1 2.500 2.500v1M10.500 17H7a2.500 2.500 0 0 1-2.500-2.500v-1"/>"#, r#"<path d="M17.500 8.750l2 2 2-2M6.500 15.250l-2-2-2 2"/>"#]),
    ]),
    ("repeat-header", &[
        (Paper, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M3.5 8.5v-3A1.5 1.5 0 0 1 5 4h14a1.5 1.5 0 0 1 1.5 1.5v3z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4" width="17" height="16" rx="1.5"/>"#, r#"<path d="M3.5 8.5h17M3.5 14.25h17M9.25 8.5V20"/>"#]),
    ]),
    ("replace", &[
        (Blue, &[r#"<circle cx="9" cy="9" r="4.5" fill="1" fill-opacity="0.25" stroke="none"/>"#]),
        (Ink, &[r#"<circle cx="9" cy="9" r="4.5"/>"#, r#"<path d="M12.25 12.25l2 2"/>"#]),
        (Green, &[r#"<path d="M13.5 18.5H20M18 16.5l2 2-2 2"/>"#]),
    ]),
    ("reset-slide", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12.5 19H5a1.5 1.5 0 0 1-1.500-1.5v-11A1.5 1.5 0 0 1 5 5h14a1.5 1.5 0 0 1 1.5 1.500v6"/>"#]),
        (Blue, &[r#"<path d="M14 17.25a3.25 3.25 0 1 0 3.250-3.250h-1.500"/>"#, r#"<path d="M16.85 12.9 15.75 14l1.100 1.100"/>"#]),
    ]),
    ("save", &[
        (Blue, &[r#"<path d="M5.5 4H16l4 4v10.500a1.5 1.5 0 0 1-1.500 1.500h-13A1.5 1.5 0 0 1 4 18.5v-13A1.5 1.5 0 0 1 5.500 4z" fill="1"/>"#]),
        (White, &[r#"<rect x="8" y="13.5" width="8" height="6.5" rx="0.5" fill="1" stroke="none"/>"#, r#"<rect x="8.5" y="4" width="6" height="4" rx="0.5" fill="1" fill-opacity="0.85" stroke="none"/>"#]),
    ]),
    ("search", &[
        (Blue, &[r#"<circle cx="10.5" cy="10.5" r="6.5" fill="1" fill-opacity="0.22" stroke="none"/>"#]),
        (Ink, &[r#"<circle cx="10.5" cy="10.5" r="6.5"/>"#]),
        (Orange, &[r#"<path d="M15.5 15.5l5 5"/>"#]),
    ]),
    ("section", &[
        (Orange, &[r#"<rect x="3.5" y="4" width="17" height="6" rx="1.5" fill="1"/>"#]),
        (Paper, &[r#"<rect x="3.5" y="13" width="7.5" height="6.5" rx="1" fill="1" stroke="none"/>"#, r#"<rect x="13" y="13" width="7.5" height="6.5" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="13" width="7.5" height="6.5" rx="1"/>"#, r#"<rect x="13" y="13" width="7.5" height="6.5" rx="1"/>"#]),
    ]),
    ("select-objects", &[
        (Green, &[r#"<path d="M12 3h9v9h-9z" fill="1" fill-opacity="0.35"/>"#]),
        (Ink, &[r#"<path d="M4 6v14l3.5-3.5 3 5 2-1-3-5 4.5-.5z" fill="1"/>"#]),
    ]),
    ("shapes", &[
        (Orange, &[r#"<rect x="11.5" y="4" width="8.5" height="8.5" rx="1" fill="1" fill-opacity="0.85"/>"#]),
        (Blue, &[r#"<circle cx="8" cy="15.5" r="4.5" fill="1" fill-opacity="0.85"/>"#]),
    ]),
    ("share", &[
        (Ink, &[r#"<path d="M8.200 10.900l7.600-3.800M8.200 13.100l7.600 3.800"/>"#]),
        (Blue, &[r#"<circle cx="6" cy="12" r="2.5" fill="1"/>"#]),
        (Green, &[r#"<circle cx="18" cy="6" r="2.5" fill="1"/>"#, r#"<circle cx="18" cy="18" r="2.5" fill="1"/>"#]),
    ]),
    ("shield", &[
        (Blue, &[r#"<path d="M12 3.5l7 2.5v5.5c0 4.5-3 7.7-7 9-4-1.3-7-4.5-7-9V6z" fill="1"/>"#]),
        (White, &[r#"<path d="M8.75 12l2.25 2.25 4.25-4.75"/>"#]),
    ]),
    ("shrink-font", &[
        (Ink, &[r#"<path d="M4 19.5 8.5 9l4.5 10.5M5.5 16h6"/>"#]),
        (Blue, &[r#"<path d="M15.5 5.5h5.5L18.25 9.5z" fill="1"/>"#]),
    ]),
    ("slide", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#]),
        (Orange, &[r#"<path d="M7.5 9.5h9"/>"#]),
        (Steel, &[r#"<path d="M7.5 13h5"/>"#]),
    ]),
    ("slide-master", &[
        (Paper, &[r#"<rect x="3.5" y="3.5" width="12" height="8.5" rx="1.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M6.5 6.75h6"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="3.5" width="12" height="8.5" rx="1.5"/>"#, r#"<path d="M7 12v6h3.5"/>"#]),
        (Blue, &[r#"<rect x="10.5" y="14.5" width="10" height="7" rx="1.25" fill="1"/>"#]),
    ]),
    ("smart-art", &[
        (Green, &[r#"<rect x="9" y="3.5" width="6" height="4.5" rx="1" fill="1"/>"#]),
        (Blue, &[r#"<rect x="3.5" y="16" width="6" height="4.5" rx="1" fill="1"/>"#]),
        (Orange, &[r#"<rect x="14.5" y="16" width="6" height="4.5" rx="1" fill="1"/>"#]),
        (Ink, &[r#"<path d="M12 8v4M6.5 16v-4h11v4"/>"#]),
    ]),
    ("solver", &[
        (Purple, &[r#"<rect x="6" y="6" width="12" height="12" rx="1.5" fill="1" fill-opacity="0.3"/>"#]),
        (Orange, &[r#"<rect x="10" y="10" width="4" height="4" rx="0.5" fill="1"/>"#]),
        (Ink, &[r#"<path d="M9.5 3v3M14.5 3v3M9.5 18v3M14.5 18v3M3 9.5h3M3 14.5h3M18 9.5h3M18 14.5h3"/>"#]),
    ]),
    ("sort-ascending", &[
        (Blue, &[r#"<path d="M3.5 11 6 4l2.500 7M4.400 8.750h3.200"/>"#]),
        (Orange, &[r#"<path d="M3.750 13.500h4.500l-4.500 6.500h4.500"/>"#]),
        (Ink, &[r#"<path d="M16 4v16M12.5 16.500 16 20l3.500-3.500"/>"#]),
    ]),
    ("sort-filter", &[
        (Blue, &[r#"<path d="M6.5 4.5v14M3.5 15.5l3 3 3-3"/>"#]),
        (Orange, &[r#"<path d="M12 5h8.500l-3.250 4.500V15l-2 1.250V9.500z" fill="1" fill-opacity="0.3"/>"#]),
    ]),
    ("sparkle", &[
        (Yellow, &[r#"<path d="M11 3.500l1.900 5.600 5.600 1.900-5.600 1.900L11 18.500l-1.900-5.600L3.500 11l5.600-1.900z" fill="1"/>"#]),
        (Purple, &[r#"<path d="M18.500 15.500v5M16 18h5"/>"#]),
    ]),
    ("spellcheck", &[
        (Ink, &[r#"<path d="M4 15.500l4-10 4 10M5.400 12h5.200"/>"#]),
        (Green, &[r#"<path d="M13 17.500l2.500 2.500 5-5.500"/>"#]),
    ]),
    ("star", &[
        (Yellow, &[r#"<path d="M12 3.5l2.600 5.400 5.900.800-4.300 4.100 1.050 5.850L12 16.900l-5.250 2.750 1.050-5.850L3.500 9.700l5.900-.800z" fill="1"/>"#]),
        (Orange, &[r#"<path d="M12 3.5l2.600 5.400 5.900.800-4.300 4.100 1.050 5.850L12 16.900l-5.250 2.750 1.050-5.850L3.500 9.700l5.900-.800z"/>"#]),
    ]),
    ("stroke-weight", &[
        (Steel, &[r#"<path d="M4 5h16"/>"#]),
        (Blue, &[r#"<rect x="3" y="9" width="18" height="3.5" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3" y="15" width="18" height="5.5" rx="1.25" fill="1" stroke="none"/>"#]),
    ]),
    ("styles", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2"/>"#]),
        (Blue, &[r#"<path d="M6.5 16 9.750 8l3.250 8M7.600 13.500h4.300"/>"#]),
        (Orange, &[r#"<circle cx="16" cy="14" r="2" fill="1"/>"#, r#"<path d="M18 12v4"/>"#]),
    ]),
    ("switch-windows", &[
        (Paper, &[r#"<rect x="7.5" y="3.5" width="13" height="10.5" rx="1.5" fill="1" stroke="none"/>"#]),
        (Orange, &[r#"<path d="M7.5 7V5A1.5 1.5 0 0 1 9 3.5h10A1.5 1.5 0 0 1 20.5 5v2z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="7.5" y="3.5" width="13" height="10.5" rx="1.5"/>"#]),
        (Paper, &[r#"<rect x="3.5" y="9" width="13" height="11.5" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M3.5 12.5v-2A1.5 1.5 0 0 1 5 9h10a1.5 1.5 0 0 1 1.5 1.5v2z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="9" width="13" height="11.5" rx="1.5"/>"#]),
    ]),
    ("symbol", &[
        (Green, &[r#"<circle cx="12" cy="7.5" r="3" fill="1"/>"#, r#"<circle cx="7.5" cy="13.5" r="3" fill="1"/>"#, r#"<circle cx="16.5" cy="13.5" r="3" fill="1"/>"#]),
        (Tan, &[r#"<path d="M12 12v8.500M9.500 20.500h5"/>"#]),
    ]),
    ("table", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Green, &[r#"<path d="M3.5 10V6.5A1.5 1.5 0 0 1 5 5h14a1.5 1.5 0 0 1 1.5 1.500V10z" fill="1" fill-opacity="0.9" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#, r#"<path d="M3.5 10h17M3.5 14.5h17M9.5 5v14M15 5v14"/>"#]),
    ]),
    ("terminal", &[
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1"/>"#]),
        (Green, &[r#"<path d="M7 9.5l3 2.5-3 2.5"/>"#]),
        (Paper, &[r#"<path d="M12.5 15h4"/>"#]),
    ]),
    ("text-box", &[
        (Paper, &[r#"<rect x="3.5" y="5.5" width="17" height="13" rx="1" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5.5" width="17" height="13" rx="1"/>"#]),
        (Blue, &[r#"<path d="M8 9.5h8M12 9.5v6"/>"#]),
    ]),
    ("text-color", &[
        (Ink, &[r#"<path d="M6.500 15.500 12 4l5.500 11.500M8.400 11.500h7.200"/>"#]),
        (Red, &[r#"<rect x="4" y="18.5" width="16" height="3" rx="1" fill="1" stroke="none"/>"#]),
    ]),
    ("text-effects", &[
        (Ink, &[r#"<path d="M4 19 9 5.500 14 19M5.800 14.500h6.400"/>"#]),
        (Purple, &[r#"<path d="M18 4.500v4M16 6.500h4M18.500 12v3M17 13.500h3"/>"#]),
    ]),
    ("transition", &[
        (Blue, &[r#"<rect x="3.5" y="6" width="8" height="12" rx="1" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="6" width="8" height="12" rx="1"/>"#]),
        (Orange, &[r#"<path d="M12.500 6H19a1.500 1.500 0 0 1 1.500 1.500v9A1.500 1.500 0 0 1 19 18h-6.500" stroke-dasharray="2 3"/>"#]),
    ]),
    ("translate", &[
        (Blue, &[r#"<rect x="3" y="3" width="10" height="10" rx="1.5" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3" y="3" width="10" height="10" rx="1.5"/>"#, r#"<path d="M13 11h6.500A1.500 1.500 0 0 1 21 12.500v7a1.500 1.500 0 0 1-1.500 1.500h-7a1.500 1.500 0 0 1-1.500-1.500V13"/>"#]),
        (Blue, &[r#"<path d="M5.500 11 8 5.500l2.500 5.500M6.400 9h3.200"/>"#]),
        (Orange, &[r#"<path d="M14 14.500h5M16.500 14.500V18.500M14.500 18.500h4"/>"#]),
    ]),
    ("unlock", &[
        (Steel, &[r#"<path d="M8 11V8a4 4 0 0 1 7.5-2"/>"#]),
        (Yellow, &[r#"<rect x="5" y="11" width="14" height="9.5" rx="1.5" fill="1"/>"#]),
    ]),
    ("user", &[
        (Blue, &[r#"<path d="M4.500 20a7.500 7.500 0 0 1 15 0z" fill="1"/>"#]),
        (Tan, &[r#"<circle cx="12" cy="8" r="4" fill="1"/>"#]),
    ]),
    ("video-camera", &[
        (Purple, &[r#"<rect x="3.5" y="6.5" width="12.5" height="11" rx="1.5" fill="1" fill-opacity="0.3" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="6.5" width="12.5" height="11" rx="1.5"/>"#]),
        (Purple, &[r#"<path d="M16 10.500l4.500-2.500v8L16 13.500" fill="1"/>"#]),
    ]),
    ("view-normal", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<rect x="11" y="7" width="7" height="6" rx="0.75" fill="1"/>"#]),
        (Steel, &[r#"<path d="M5.75 8h.5M5.75 11.5h.5M5.75 15h.5"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/>"#, r#"<path d="M8.5 4.5v15"/>"#, r#"<path d="M11 16.5h7"/>"#]),
    ]),
    ("view-notes-page", &[
        (Paper, &[r#"<rect x="5" y="3" width="14" height="18" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<rect x="7.5" y="5.5" width="9" height="6" rx="0.75" fill="1"/>"#]),
        (Ink, &[r#"<rect x="5" y="3" width="14" height="18" rx="1.5"/>"#, r#"<path d="M8 14.5h8M8 17.5h5"/>"#]),
    ]),
    ("view-outline", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/>"#, r#"<path d="M10.5 9h6.5M13 12.5h4M10.5 16h6.5"/>"#]),
        (Blue, &[r#"<path d="M7 9h.5M7 16h.5"/>"#]),
        (Orange, &[r#"<path d="M9.5 12.5h.5"/>"#]),
    ]),
    ("view-reading", &[
        (Paper, &[r#"<path d="M12 6.5C10 5 7.5 4.5 4 4.5V18c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4.5c-3.5 0-6 .5-8 2z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<path d="M12 6.5C10 5 7.5 4.5 4 4.5V18c3.5 0 6 .5 8 2 2-1.5 4.5-2 8-2V4.5c-3.5 0-6 .5-8 2z"/>"#, r#"<path d="M12 6.5V20"/>"#]),
        (Blue, &[r#"<path d="M6.5 8.5c1.2 0 2.2.2 3 .5M6.5 12c1.2 0 2.2.2 3 .5M17.5 8.5c-1.2 0-2.2.2-3 .5M17.5 12c-1.2 0-2.2.2-3 .5"/>"#]),
    ]),
    ("view-sorter", &[
        (Orange, &[r#"<rect x="3.5" y="5" width="7" height="5.5" rx="1" fill="1"/>"#]),
        (Blue, &[r#"<rect x="13.5" y="5" width="7" height="5.5" rx="1" fill="1"/>"#, r#"<rect x="3.5" y="13.5" width="7" height="5.5" rx="1" fill="1"/>"#, r#"<rect x="13.5" y="13.5" width="7" height="5.5" rx="1" fill="1"/>"#]),
    ]),
    ("volume", &[
        (Ink, &[r#"<path d="M4 9.500h3.500l4.500-4v13l-4.500-4H4z" fill="1"/>"#]),
        (Blue, &[r#"<path d="M15.500 9a4.250 4.250 0 0 1 0 6"/>"#, r#"<path d="M18 6.500a8 8 0 0 1 0 11"/>"#]),
    ]),
    ("window", &[
        (Paper, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5" fill="1" stroke="none"/>"#]),
        (Blue, &[r#"<path d="M3.5 9V6A1.5 1.5 0 0 1 5 4.5h14A1.5 1.5 0 0 1 20.5 6v3z" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="4.5" width="17" height="15" rx="1.5"/>"#, r#"<path d="M3.5 9h17"/>"#]),
    ]),
    ("word-art", &[
        (Orange, &[r#"<path d="M4 17.5c4-3 12-3 16 0"/>"#]),
        (Blue, &[r#"<path d="M7.5 14 12 4l4.500 10M9.100 10.500h5.800"/>"#]),
    ]),
    ("wrap-text", &[
        (Green, &[r#"<rect x="8.5" y="8.5" width="7" height="7" rx="0.5" fill="1" fill-opacity="0.35"/>"#]),
        (Ink, &[r#"<path d="M4 4.5h16M4 8.5h2M18 8.5h2M4 12h2M18 12h2M4 15.5h2M18 15.5h2M4 19.5h16"/>"#]),
    ]),
    ("zoom-actual", &[
        (Paper, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5" fill="1" stroke="none"/>"#]),
        (Ink, &[r#"<rect x="3.5" y="5" width="17" height="14" rx="1.5"/>"#]),
        (Blue, &[r#"<path d="M7 9.75l1.5-1v6.5M15.5 9.75l1.5-1v6.5"/>"#, r#"<path d="M12.25 10.5v.01M12.25 13.75v.01"/>"#]),
    ]),
];

/// A drawing tool: its name, the parts in its colour, the parts in the ink and the parts in white.
type Tinted = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

/// The drawing tools: a body filled with the colour the tool draws in, then its outline in the ink
/// and its details in white, so a black pen, a red pen and a yellow highlighter are told apart.
#[rustfmt::skip]
static TINTED: &[Tinted] = &[
    ("highlight",
        &[r#"<path d="M14.5 4.5l5 5L11 18H6v-5z" fill="1" stroke="none"/>"#, r#"<path d="M4 21h9"/>"#],
        &[r#"<path d="M14.5 4.5l5 5L11 18H6v-5z"/>"#],
        &[]),
    ("pen",
        &[r#"<path d="M12 3.5l5 9-2.5 6h-5L7 12.5z" fill="1" stroke="none"/>"#, r#"<path d="M7.5 21h9"/>"#],
        &[r#"<path d="M12 3.5l5 9-2.5 6h-5L7 12.5z"/>"#],
        &[r#"<path d="M12 5.5v6.5"/>"#, r#"<circle cx="12" cy="13.5" r="1.25" fill="1" stroke="none"/>"#]),
    ("pencil",
        &[r#"<path d="M15.5 3.6a2.12 2.12 0 0 1 3 3L8 17l-4 1.5L5.5 14.5z" fill="1" stroke="none"/>"#, r#"<path d="M10 21h9"/>"#],
        &[r#"<path d="M15.5 3.6a2.12 2.12 0 0 1 3 3L8 17l-4 1.5L5.5 14.5z"/>"#],
        &[r#"<path d="M14 6l2.25 2.25"/>"#]),
];

/// Paints the drawing tool called `name` (`pen`, `pencil`, `highlight`) with the colour it draws
/// in. False, with nothing painted, for any other name.
pub fn paint_tinted(p: &Painter, rect: Rect, name: &str, tint: Color32, ink: Color32) -> bool {
    let Some((_, body, outline, detail)) = TINTED.iter().find(|(n, ..)| *n == name) else {
        return false;
    };
    let dark = p.ctx().global_style().visuals.dark_mode;
    let layers = [
        (Role::Tint(tint), *body),
        (Role::Ink, *outline),
        (Role::White, *detail),
    ];
    paint_layers(p, rect, &layers, ink, dark)
}

/// The layers of the composed icon called `name`.
fn layers(name: &str) -> Option<&'static [Layer]> {
    COMPOSED
        .binary_search_by(|(n, _)| (*n).cmp(name))
        .ok()
        .and_then(|i| COMPOSED.get(i))
        .map(|(_, l)| *l)
}

/// Whether NDL Office has a composed drawing for the icon called `name`.
pub fn is_composed(name: &str) -> bool {
    layers(name).is_some()
}

/// Paints the composed icon called `name` into the square `rect`. `ink` is the theme's icon
/// colour (the outlines). False, with nothing painted, when there is no composed drawing for it.
pub fn paint_composed(p: &Painter, rect: Rect, name: &str, ink: Color32, dark: bool) -> bool {
    let Some(layers) = layers(name) else {
        return false;
    };
    paint_layers(p, rect, layers, ink, dark)
}

fn paint_layers(p: &Painter, rect: Rect, layers: &[Layer], ink: Color32, dark: bool) -> bool {
    let side = rect.width().min(rect.height());
    // A touch finer than the bold glyph so filled parts keep their shape at ribbon sizes.
    let stroke = Some((side / 24.0 * 1.9).max(1.0));
    for (role, els) in layers {
        let layer = Icon {
            name: "",
            group: "",
            body: els,
            bold: &[],
            accent: &[],
        };
        let style = Style {
            ink: role.color(ink, dark),
            accent: None,
            bold: true,
            stroke,
        };
        if !paint(p, rect, &layer, style) {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composed_icons_are_sorted_named_after_ndl_icons_and_use_more_than_one_colour() {
        assert!(COMPOSED.windows(2).all(|w| w[0].0 < w[1].0));
        for (name, layers) in COMPOSED {
            assert!(
                crate::icons::get(name).is_some(),
                "{name} is not an NDL icon"
            );
            let mut roles: Vec<Role> = layers.iter().map(|(r, _)| *r).collect();
            roles.dedup();
            assert!(roles.len() >= 2 || *name == "filter", "{name}");
        }
    }

    #[test]
    fn a_drawing_tool_is_painted_with_the_colour_it_draws_in() {
        let ctx = egui::Context::default();
        let red = Color32::from_rgb(200, 30, 40);
        let mut painted = Vec::new();
        let out = ctx.run_ui(egui::RawInput::default(), |ui| {
            let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(28.0, 28.0));
            for name in ["pen", "pencil", "highlight", "save"] {
                painted.push(paint_tinted(ui.painter(), rect, name, red, Color32::BLACK));
            }
        });
        assert_eq!(painted, [true, true, true, false]);
        let mut tinted = 0;
        for s in &out.shapes {
            if format!("{:?}", s.shape).contains(&format!("{red:?}")) {
                tinted += 1;
            }
        }
        out.drop_without_applying_deltas();
        assert!(tinted >= 3, "{tinted}");
    }

    #[test]
    fn roles_differ_between_themes() {
        let ink = Color32::from_rgb(1, 2, 3);
        for r in [
            Paper, White, Blue, Green, Orange, Red, Purple, Teal, Yellow, Steel,
        ] {
            assert_ne!(r.color(ink, false), r.color(ink, true), "{r:?}");
        }
        assert_eq!(Ink.color(ink, true), ink);
        assert_ne!(Tan.color(ink, false), ink);
    }
}
