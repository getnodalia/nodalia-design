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

/// Korean, Arabic (with Persian and Kurdish) and Armenian, which Arco draws in fonts of their own: a
/// name and its face. They stand right behind Arco in a stack.
pub type Scripts = [(&'static str, &'static [u8]); 3];
/// Beside regular and medium text.
pub const SCRIPTS: Scripts = [
    (
        "Nodalia-UI-Korean",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoKR-Regular.ttf"),
    ),
    (
        "Nodalia-UI-Arabic",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoArabic-Regular.ttf"),
    ),
    (
        "Nodalia-UI-Armenian",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoArmenian-Regular.ttf"),
    ),
];
/// Beside semibold and bold text.
pub const SCRIPTS_STRONG: Scripts = [
    (
        "Nodalia-UI-Korean-SemiBold",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoKR-SemiBold.ttf"),
    ),
    (
        "Nodalia-UI-Arabic-SemiBold",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoArabic-SemiBold.ttf"),
    ),
    (
        "Nodalia-UI-Armenian-SemiBold",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoArmenian-SemiBold.ttf"),
    ),
];
/// Beside [`MONO`], on its cell: a syllable of Korean takes two.
pub const SCRIPTS_MONO: Scripts = [
    (
        "Nodalia-UI-Mono-Korean",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoMonoKR-Regular.ttf"),
    ),
    (
        "Nodalia-UI-Mono-Arabic",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoMonoArabic-Regular.ttf"),
    ),
    (
        "Nodalia-UI-Mono-Armenian",
        include_bytes!("../../../fonts/nodalia-arco-scripts/NodaliaArcoMonoArmenian-Regular.ttf"),
    ),
];

/// The scripts that go with a role of [`weight`].
#[doc(hidden)]
pub fn scripts(role: usize) -> Scripts {
    match role {
        4 => SCRIPTS_MONO,
        2 | 3 => SCRIPTS_STRONG,
        _ => SCRIPTS,
    }
}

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
pub use color::install_emoji;
/// Needs the `color-emoji` feature; without it nothing changes.
#[cfg(not(feature = "color-emoji"))]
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
        $crate::scripts!($gui, $defs);
        $crate::install_emoji(&mut $defs);
    }};
}

/// Puts [`SCRIPTS`] right behind the first face of every UI stack, before any other font of those
/// languages. `install!` does it already; call it after placing [`UI`] or [`TECHNICAL`] by hand.
#[macro_export]
macro_rules! scripts {
    ($gui:ident, $defs:ident) => {{
        let definitions = &mut $defs;
        let mut stacks = Vec::new();
        for family in definitions.families.keys() {
            let role = match family {
                $gui::FontFamily::Proportional => Some(0),
                $gui::FontFamily::Monospace => Some(4),
                $gui::FontFamily::Name(name) => $crate::weight(name.as_ref()),
            };
            if let Some(role) = role {
                stacks.push((family.clone(), role));
            }
        }
        for (family, role) in stacks {
            for (at, (name, bytes)) in $crate::scripts(role).into_iter().enumerate() {
                definitions.font_data.insert(
                    name.to_owned(),
                    ::std::sync::Arc::new($gui::FontData::from_static(bytes)),
                );
                let stack = definitions.families.entry(family.clone()).or_default();
                stack.retain(|entry| entry != name);
                stack.insert((at + 1).min(stack.len()), name.to_owned());
            }
        }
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
    /// The part of egui the macros touch. With `color-emoji`, `color.rs` tests them on epaint itself.
    #[cfg(not(feature = "color-emoji"))]
    mod gui {
        use std::{collections::BTreeMap, sync::Arc};
        #[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
        pub enum FontFamily {
            Proportional,
            Monospace,
            Name(Arc<str>),
        }
        pub struct FontData(pub &'static [u8]);
        impl FontData {
            pub fn from_static(bytes: &'static [u8]) -> Self {
                Self(bytes)
            }
        }
        #[derive(Default)]
        pub struct FontDefinitions {
            pub font_data: BTreeMap<String, Arc<FontData>>,
            pub families: BTreeMap<FontFamily, Vec<String>>,
        }
    }

    #[cfg(not(feature = "color-emoji"))]
    #[test]
    fn scripts_stand_between_arco_and_the_other_fallbacks() {
        let mut fonts = gui::FontDefinitions::default();
        let name = |n: &str| gui::FontFamily::Name(n.into());
        for family in [
            gui::FontFamily::Proportional,
            gui::FontFamily::Monospace,
            name("semibold"),
            name("document"),
        ] {
            fonts.families.insert(family, vec!["cjk".to_owned()]);
        }
        install!(gui, fonts, UI);
        let stack = |f: gui::FontFamily| {
            fonts.families[&f]
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            stack(gui::FontFamily::Proportional),
            [
                "Nodalia-UI-Regular",
                "Nodalia-UI-Korean",
                "Nodalia-UI-Arabic",
                "Nodalia-UI-Armenian",
                "cjk"
            ]
        );
        assert_eq!(
            stack(gui::FontFamily::Monospace),
            [
                "Nodalia-UI-Mono",
                "Nodalia-UI-Mono-Korean",
                "Nodalia-UI-Mono-Arabic",
                "Nodalia-UI-Mono-Armenian",
                "cjk"
            ]
        );
        assert_eq!(stack(name("semibold"))[1], "Nodalia-UI-Korean-SemiBold");
        assert_eq!(stack(name("document")), ["cjk"]);
        // twice changes nothing
        let before = fonts.families.clone();
        scripts!(gui, fonts);
        assert_eq!(fonts.families, before);
        assert_eq!(fonts.font_data["Nodalia-UI-Korean"].0, SCRIPTS[0].1);
    }
    #[test]
    fn static_faces_and_licence() {
        for (_, face) in SCRIPTS
            .into_iter()
            .chain(SCRIPTS_STRONG)
            .chain(SCRIPTS_MONO)
        {
            assert_eq!(&face[..4], b"\x00\x01\x00\x00");
        }
        for face in UI.into_iter().chain(TECHNICAL).chain([MONO]) {
            assert_eq!(&face[..4], b"\x00\x01\x00\x00");
            assert!(face.len() <= 512 * 1024);
        }
        assert!(LICENCE.contains("SIL OPEN FONT LICENSE Version 1.1"));
        assert_ne!(UI[0], TECHNICAL[0]);
    }
}
