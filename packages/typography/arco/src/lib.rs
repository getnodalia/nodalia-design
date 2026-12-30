//! Static UI faces under SIL OFL 1.1. The host supplies its own version of egui.
//! Only the UI stacks are changed. Document, maths and icon families stay separate.

/// Include this licence with redistributed application assets.
pub const LICENCE: &str = include_str!("../../../fonts/nodalia-arco/OFL.txt");
/// Regular, medium, semibold and bold, in that order.
pub type Faces = [&'static [u8]; 4];
macro_rules! faces {
    ($prefix:literal) => {
        [
            include_bytes!(concat!($prefix, "-Regular.ttf")),
            include_bytes!(concat!($prefix, "-Medium.ttf")),
            include_bytes!(concat!($prefix, "-SemiBold.ttf")),
            include_bytes!(concat!($prefix, "-Bold.ttf")),
        ]
    };
}
/// System, office and creative applications.
pub const UI: Faces = faces!("../../../fonts/nodalia-arco/NodaliaArco");
/// Engineering applications.
pub const TECHNICAL: Faces =
    faces!("../../../egui/crate/fonts/nodalia-arco-tecnica/NodaliaArcoTecnica");
/// Code, fixed-width values and terminals.
pub const MONO: &[u8] =
    include_bytes!("../../../egui/crate/fonts/nodalia-arco-mono/NodaliaArcoMono-Regular.ttf");

/// Exact UI aliases only. Never infer the role of a user-supplied font from its suffix.
#[doc(hidden)]
pub fn weight(name: &str) -> Option<usize> {
    match name {
        "ui" => Some(0),
        "mono" => Some(4),
        "strong" | "ui-strong" => Some(2),
        "medium" | "ui-medium" | "ndl-sans-medium" | "ndl-inter-500" | "Inter-Medium"
        | "promedium" | "proMedium" | "torno-medium" => Some(1),
        "semibold" | "ui-semibold" | "ndl-sans-semibold" | "ndl-inter-600" | "Inter-SemiBold"
        | "torno-semibold" => Some(2),
        "bold" | "ui-bold" | "ndl-sans-bold" | "display" | "Sora-Display" | "torno-bold" => Some(3),
        _ => None,
    }
}

/// Family name for emoji pickers, where even text-default symbols need colour.
pub const EMOJI_NAME: &str = "Nodalia-Emoji";
/// Redistribute the Unicode notice with the OFL when shipping the emoji font.
pub const UNICODE_NOTICE: &str =
    include_str!("../../../gtk/crate/fonts/nodalia-emoji/UNICODE-LICENSE.txt");

#[cfg(feature = "color-emoji")]
mod color;

#[cfg(feature = "color-emoji")]
#[doc(hidden)]
pub use color::install_emoji;
#[cfg(not(feature = "color-emoji"))]
#[doc(hidden)]
pub fn install_emoji<T>(_definitions: &mut T) {}

/// Install once after assembling system and script fallbacks and before applying user choices.
/// Pass the local egui import, a mutable definitions variable and UI or TECHNICAL.
#[macro_export]
macro_rules! install {
    ($gui:ident, $defs:ident, $suite:ident) => {{
        let faces = $crate::$suite;
        let definitions = &mut $defs;
        let mut stacks = vec![
            ($gui::FontFamily::Proportional, 0usize),
            ($gui::FontFamily::Monospace, 4usize),
        ];
        for family in definitions.families.keys() {
            if let $gui::FontFamily::Name(name) = family {
                if let Some(weight) = $crate::weight(name.as_ref()) {
                    stacks.push((family.clone(), weight));
                }
            }
        }
        for (family, role) in stacks {
            let name = [
                "Nodalia-UI-Regular",
                "Nodalia-UI-Medium",
                "Nodalia-UI-SemiBold",
                "Nodalia-UI-Bold",
                "Nodalia-UI-Mono",
            ][role];
            let bytes = if role == 4 { $crate::MONO } else { faces[role] };
            definitions.font_data.insert(
                name.to_owned(),
                ::std::sync::Arc::new($gui::FontData::from_static(bytes)),
            );
            let stack = definitions.families.entry(family).or_default();
            stack.retain(|entry| entry != name);
            stack.insert(0, name.to_owned());
        }
        $crate::install_emoji(definitions);
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_ui_roles() {
        for name in [
            "cell-bold",
            "math-bold",
            "document",
            "user-display",
            "symbols",
            "emoji",
            "arabic-semibold",
        ] {
            assert_eq!(weight(name), None);
        }
        assert_eq!(weight("ndl-sans-medium"), Some(1));
        assert_eq!(weight("ui-semibold"), Some(2));
        assert_eq!(weight("display"), Some(3));
        assert_eq!(weight("mono"), Some(4));
        assert_eq!(weight("ui"), Some(0));
    }
    #[test]
    fn static_faces_and_licence() {
        for face in UI.into_iter().chain(TECHNICAL).chain([MONO]) {
            assert_eq!(&face[..4], b"\x00\x01\x00\x00");
            assert!(face.len() <= 512 * 1024);
        }
        assert!(LICENCE.contains("SIL OPEN FONT LICENSE Version 1.1"));
        assert_ne!(UI[0], TECHNICAL[0]);
    }
}
