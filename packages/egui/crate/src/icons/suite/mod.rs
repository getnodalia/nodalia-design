//! The Nodalia suite icons: one language of solid pieces for Creator, Office, Engineering,
//! Enterprise and the system, generated from `packages/icons/suite` so every app draws the same
//! artwork.
//!
//! The grammar comes from the Nodalia mark: solid pieces, a constant joint between them, and one
//! piece, the node, that carries the colour. Each icon is drawn once and has two [`Finish`]es, and
//! each [`Suite`] says which one it uses. An icon for something the functional set
//! ([`super::get`]) also draws has the same name there. With the `egui` feature, [`paint`] draws
//! one into an `egui::Painter`.
//!
//! ```
//! use nodalia_theme::icons::suite::{self, Finish, Suite};
//!
//! let pen = suite::get("pen").expect("the suites have a pen");
//! assert_eq!(pen.suite, Suite::Creator);
//! assert_eq!(pen.suite.finish(), Finish::Node);
//! assert!(suite::get("no-such-icon").is_none());
//! ```

#[rustfmt::skip]
mod data;

#[cfg(feature = "egui")]
mod draw;
#[cfg(feature = "egui")]
pub(crate) use draw::{on_fill, SMALLEST};
#[cfg(feature = "egui")]
pub use draw::{paint, paint_color_drawing, paint_color_tool, paint_drawing, paint_tool, Colors};

/// The side of the square box every icon is drawn in.
pub const BOX: f32 = 24.0;

/// How an icon's pieces are coloured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Ink, with the node in the app's accent.
    Node,
    /// Every piece in the colour of what it is.
    Color,
}

/// The suite an icon was drawn for. Any app can use any icon, in its own suite's finish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suite {
    Creator,
    Office,
    Engineering,
    Enterprise,
    /// The operating system, and what every app shares.
    System,
}

impl Suite {
    /// The finish the suite's interface uses.
    pub const fn finish(self) -> Finish {
        match self {
            Suite::Office | Suite::Engineering => Finish::Color,
            Suite::Creator | Suite::Enterprise | Suite::System => Finish::Node,
        }
    }
}

/// What a piece is in the drawing: its colour in [`Finish::Node`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Body,
    /// A quieter body, behind or beside the first.
    Second,
    /// The piece that carries the colour.
    Node,
    /// What fills a hole in [`Finish::Color`]. [`Finish::Node`] leaves the hole open.
    Inlay,
}

/// One solid piece, the joints and holes already cut out of it.
#[derive(Debug, PartialEq, Eq)]
pub struct Shape {
    pub role: Role,
    /// Its colour in [`Finish::Color`].
    pub tint: Tint,
    /// Its outlines and holes in hundredths of the grid. An outline runs clockwise on screen, a
    /// hole the other way.
    pub rings: &'static [&'static [(i16, i16)]],
}

/// One suite icon.
#[derive(Debug, PartialEq, Eq)]
pub struct SuiteIcon {
    /// Its kebab-case name.
    pub name: &'static str,
    pub suite: Suite,
    /// The drawing, back to front.
    pub shapes: &'static [Shape],
}

pub use data::Tint;

/// Every suite icon, sorted by name.
pub fn all() -> &'static [SuiteIcon] {
    &data::ICONS
}

/// The suite icon called `name`.
pub fn get(name: &str) -> Option<&'static SuiteIcon> {
    let icons = all();
    icons
        .binary_search_by(|i| i.name.cmp(name))
        .ok()
        .and_then(|i| icons.get(i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_sorted_and_unique() {
        assert!(all().windows(2).all(|w| w[0].name < w[1].name));
        assert!(all().len() >= 60);
    }

    #[test]
    fn every_icon_can_be_found_and_has_a_node() {
        for icon in all() {
            assert_eq!(get(icon.name), Some(icon));
            assert!(
                icon.shapes.iter().any(|s| s.role == Role::Node),
                "{}",
                icon.name
            );
        }
    }

    #[test]
    fn every_piece_is_closed_and_inside_the_box() {
        for icon in all() {
            for shape in icon.shapes {
                assert!(!shape.rings.is_empty(), "{}", icon.name);
                for ring in shape.rings {
                    assert!(ring.len() >= 3, "{}", icon.name);
                    assert!(
                        ring.iter()
                            .all(|&(x, y)| (0..=2400).contains(&x) && (0..=2400).contains(&y)),
                        "{} leaves the box",
                        icon.name
                    );
                }
            }
        }
    }

    #[test]
    fn tints_are_indexed_in_order() {
        for (i, tint) in Tint::ALL.iter().enumerate() {
            assert_eq!(tint.index(), i);
        }
    }
}
