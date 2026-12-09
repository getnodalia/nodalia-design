// SPDX-License-Identifier: MIT
//! Interface density, one setting for the whole suite (Preferences > Appearance). Compact is for
//! people who work all day with many panels open; Comfortable for touch and small displays.
//! Standard is the metrics `engineering::layout` documents.

/// How tightly the interface is packed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Density {
    Compact,
    #[default]
    Standard,
    Comfortable,
}

impl Density {
    pub const ALL: [Density; 3] = [Density::Compact, Density::Standard, Density::Comfortable];

    /// The multiplier applied to row heights and paddings.
    pub fn scale(self) -> f32 {
        match self {
            Density::Compact => 0.86,
            Density::Standard => 1.0,
            Density::Comfortable => 1.16,
        }
    }

    /// `base` (the standard metric) at this density, rounded to a whole point so lines stay crisp.
    pub fn px(self, base: f32) -> f32 {
        (base * self.scale()).round().max(1.0)
    }

    /// The stored name.
    pub fn id(self) -> &'static str {
        match self {
            Density::Compact => "compact",
            Density::Standard => "standard",
            Density::Comfortable => "comfortable",
        }
    }

    /// Reads a stored name; anything unknown is Standard, so a corrupt settings file cannot
    /// leave the interface unusable.
    pub fn from_id(id: &str) -> Density {
        Density::ALL
            .into_iter()
            .find(|d| d.id() == id)
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_the_documented_metric() {
        assert_eq!(Density::Standard.px(26.0), 26.0);
        assert!(Density::Compact.px(26.0) < 26.0);
        assert!(Density::Comfortable.px(26.0) > 26.0);
    }

    #[test]
    fn names_round_trip_and_junk_falls_back() {
        for d in Density::ALL {
            assert_eq!(Density::from_id(d.id()), d);
        }
        assert_eq!(Density::from_id("𝔧unk"), Density::Standard);
        assert!(Density::Compact.px(0.1) >= 1.0);
    }
}
