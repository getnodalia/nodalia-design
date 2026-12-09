// SPDX-License-Identifier: MIT
//! Colours with one meaning in every engineering app. An app's accent identifies the app and is
//! used sparingly; these identify *what a thing is*, so a user moving from Torno to Vortia to
//! Circuito reads selection, errors and result states the same way.
//!
//! Every meaning also has a [`Meaning::glyph`], because colour alone is not an accessible
//! signal: a colour-blind user (and a greyscale print) can still tell a failed check from a
//! passed one.

use egui::Color32;

use super::Look;
use crate::for_egui::color;

/// What a coloured thing is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Meaning {
    /// What the user has picked.
    Selection,
    /// What a click would pick (under the pointer).
    Preselection,
    /// Model geometry that is part of the result.
    Geometry,
    /// Construction and reference geometry (axes, planes, helper lines).
    Construction,
    /// A running or live simulation.
    Simulation,
    /// A verified result: checked against a reference or by an independent method.
    Verified,
    /// A result that is computed but not yet checked, or from an experimental method.
    Experimental,
    /// A partial result: the run stopped early or inputs are missing.
    Incomplete,
    /// A calculation that did not converge, or a check that failed.
    Unconverged,
    /// Something to look at that does not stop work.
    Warning,
    /// Something that stops work.
    Error,
}

impl Meaning {
    /// The colour in `look`'s mode.
    pub fn color(self, look: &Look) -> Color32 {
        let p = &look.palette;
        color(match self {
            Meaning::Selection => p.accent_default,
            Meaning::Preselection => p.accent_hover,
            Meaning::Geometry => p.text_primary,
            Meaning::Construction => p.text_tertiary,
            Meaning::Simulation => p.status_info_fg,
            Meaning::Verified => p.status_success_fg,
            Meaning::Experimental => p.text_link,
            Meaning::Incomplete => p.status_warning_fg,
            Meaning::Unconverged | Meaning::Error => p.status_danger_fg,
            Meaning::Warning => p.status_warning_fg,
        })
    }

    /// The tint behind a badge or a row of this meaning.
    pub fn background(self, look: &Look) -> Color32 {
        let p = &look.palette;
        color(match self {
            Meaning::Verified => p.status_success_bg,
            Meaning::Incomplete | Meaning::Warning => p.status_warning_bg,
            Meaning::Unconverged | Meaning::Error => p.status_danger_bg,
            Meaning::Simulation | Meaning::Experimental => p.status_info_bg,
            Meaning::Selection | Meaning::Preselection => p.accent_subtle,
            Meaning::Geometry | Meaning::Construction => p.surface_sunken,
        })
    }

    /// A short mark that carries the meaning without colour.
    pub fn glyph(self) -> &'static str {
        match self {
            Meaning::Verified => "✓",
            Meaning::Experimental => "β",
            Meaning::Incomplete => "…",
            Meaning::Unconverged => "✕",
            Meaning::Warning => "!",
            Meaning::Error => "⛔",
            Meaning::Simulation => "▶",
            Meaning::Selection
            | Meaning::Preselection
            | Meaning::Geometry
            | Meaning::Construction => "",
        }
    }
}

/// The three axes, as every app draws them: X red, Y green, Z blue.
pub fn axis_colors(look: &Look) -> [Color32; 3] {
    let p = &look.palette;
    [
        color(p.status_danger_fg),
        color(p.status_success_fg),
        color(p.status_info_fg),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Mode};

    const ALL: [Meaning; 11] = [
        Meaning::Selection,
        Meaning::Preselection,
        Meaning::Geometry,
        Meaning::Construction,
        Meaning::Simulation,
        Meaning::Verified,
        Meaning::Experimental,
        Meaning::Incomplete,
        Meaning::Unconverged,
        Meaning::Warning,
        Meaning::Error,
    ];

    #[test]
    fn failure_states_never_look_like_success() {
        for mode in [Mode::Light, Mode::Dark] {
            let look = Look::new(mode.palette_with(Accent::Vortia));
            assert_ne!(
                Meaning::Verified.color(&look),
                Meaning::Unconverged.color(&look)
            );
            assert_ne!(Meaning::Verified.color(&look), Meaning::Error.color(&look));
        }
    }

    #[test]
    fn every_state_that_judges_a_result_has_a_glyph() {
        for m in [
            Meaning::Verified,
            Meaning::Experimental,
            Meaning::Incomplete,
            Meaning::Unconverged,
            Meaning::Warning,
            Meaning::Error,
        ] {
            assert!(!m.glyph().is_empty(), "{m:?}");
        }
        let look = Look::new(Mode::Light.palette_with(Accent::Torno));
        for m in ALL {
            let _ = (m.color(&look), m.background(&look));
        }
    }
}
