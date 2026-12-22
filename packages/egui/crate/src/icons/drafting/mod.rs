//! NDL's drafting icons: the coloured drawings the CAD editors (Forja, Vortia) use for their 2D
//! tools, generated from `packages/icons/drafting` so every app draws the same artwork.
//!
//! An icon is a list of [`Part`]s on a 32 x 32 box, coloured by [`Role`]: what the tool makes is in
//! the app's accent, what was there is grey, what the person picks is blue, what the drawing finds
//! is green and what goes away is red and dashed. Under [`SMALL_UNDER`] points it is a second,
//! simpler drawing. With the `egui` feature, [`paint`] draws one into an `egui::Painter`.
//!
//! ```
//! let mirror = nodalia_theme::icons::drafting::get("mirror").expect("NDL has a mirror icon");
//! assert_eq!(mirror.group, "modify");
//! assert!(nodalia_theme::icons::drafting::get("no-such-icon").is_none());
//! ```

#[rustfmt::skip]
mod data;

#[cfg(feature = "egui")]
mod draw;
#[cfg(feature = "egui")]
pub use draw::{paint, Roles};

/// The side of the square box every icon is drawn in.
pub const BOX: f32 = 32.0;

/// Below this many points an icon uses its [`Drafting::small`] drawing.
pub const SMALL_UNDER: f32 = 26.0;

/// The colour a part is drawn in, by what it means to the tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Lettering and the cursor.
    Ink,
    /// What is already in the drawing, and the faces it encloses.
    Old,
    OldFill,
    /// What the tool makes or changes, in the app's accent.
    Made,
    MadeFill,
    /// What the person picks, and motions.
    Pick,
    PickFill,
    /// What goes away.
    Gone,
    /// A point the drawing finds: a centre, a tangency.
    Snap,
    /// Where something was, and references.
    Guide,
    /// A lit bulb, a sun.
    Light,
    /// The ground behind the icon, around marks that sit on a line.
    Halo,
}

impl Role {
    /// Every role, in the order of [`Role::index`].
    pub const ALL: [Role; 12] = [
        Role::Ink,
        Role::Old,
        Role::OldFill,
        Role::Made,
        Role::MadeFill,
        Role::Pick,
        Role::PickFill,
        Role::Gone,
        Role::Snap,
        Role::Guide,
        Role::Light,
        Role::Halo,
    ];

    /// The position of the role in [`Role::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// One drawn element: a path on the 32 box, filled and/or stroked.
#[derive(Debug, PartialEq)]
pub struct Part {
    /// The SVG path data (absolute M L C A Z).
    pub d: &'static str,
    pub fill: Option<Role>,
    pub stroke: Option<Role>,
    /// The stroke width on the 32 box.
    pub width: f32,
    /// The dash and gap of a dashed stroke, on the 32 box.
    pub dash: Option<(f32, f32)>,
}

/// One drafting icon.
#[derive(Debug, PartialEq)]
pub struct Drafting {
    /// Its kebab-case name.
    pub name: &'static str,
    /// The group it is listed under (`draw`, `modify`, `dimension`, ...).
    pub group: &'static str,
    /// The drawing, back to front.
    pub parts: &'static [Part],
    /// The simpler drawing for sizes under [`SMALL_UNDER`].
    pub small: &'static [Part],
}

/// Every drafting icon, sorted by name.
pub fn all() -> &'static [Drafting] {
    &data::ICONS
}

/// The drafting icon called `name`.
pub fn get(name: &str) -> Option<&'static Drafting> {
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
        assert!(all().len() >= 110);
    }

    #[test]
    fn every_icon_can_be_found_and_has_both_drawings() {
        for icon in all() {
            assert_eq!(get(icon.name), Some(icon));
            assert!(!icon.parts.is_empty() && !icon.small.is_empty());
        }
    }

    #[test]
    fn roles_are_indexed_in_order() {
        for (i, role) in Role::ALL.iter().enumerate() {
            assert_eq!(role.index(), i);
        }
    }
}
