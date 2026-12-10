// SPDX-License-Identifier: MIT
//! Experience profile, one setting for the whole Engineering suite (Preferences > General).
//!
//! The profile changes **presentation only**: whether explanations are offered, whether the
//! calculation trace is shown inline, how many confirmations risky actions ask for. It never
//! changes a result, a file, a command or the set of available features, and apps must keep it
//! that way (each app tests that one document gives identical results under all three profiles;
//! see `standards/engineering-contracts.md` in getnodalia/foundation, section 3).

/// How much guidance the interface offers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ExperienceProfile {
    /// Explains concepts and methods on request: equations, hypotheses, units, common mistakes.
    Learning,
    /// Everyday university and professional work: no intrusive explanations.
    #[default]
    Standard,
    /// Maximum density and control: no hints, minimal confirmations.
    Expert,
}

/// What the interface offers under a profile. Presentation only: there is deliberately no field
/// that could enable or disable a feature, a solver or a file format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// Offer an "Explain" affordance on results (opens the recorded calculation trace).
    pub offer_explanations: bool,
    /// Show unit and definition hints on hover or focus of variables.
    pub variable_hints: bool,
    /// Show the calculation trace next to results without asking.
    pub trace_inline: bool,
    /// Ask before actions that discard work or invalidate results.
    pub confirm_risky: bool,
    /// Offer the denser layout by default (see [`super::density::Density`]).
    pub prefer_dense: bool,
}

impl ExperienceProfile {
    pub const ALL: [ExperienceProfile; 3] = [
        ExperienceProfile::Learning,
        ExperienceProfile::Standard,
        ExperienceProfile::Expert,
    ];

    /// The stored name.
    pub fn id(self) -> &'static str {
        match self {
            ExperienceProfile::Learning => "learning",
            ExperienceProfile::Standard => "standard",
            ExperienceProfile::Expert => "expert",
        }
    }

    /// Reads a stored name; anything unknown is Standard, so a corrupt settings file cannot
    /// change how the interface behaves in a surprising direction.
    pub fn from_id(id: &str) -> ExperienceProfile {
        ExperienceProfile::ALL
            .into_iter()
            .find(|p| p.id() == id)
            .unwrap_or_default()
    }

    /// What the interface offers under this profile.
    pub fn presentation(self) -> Presentation {
        match self {
            ExperienceProfile::Learning => Presentation {
                offer_explanations: true,
                variable_hints: true,
                trace_inline: true,
                confirm_risky: true,
                prefer_dense: false,
            },
            ExperienceProfile::Standard => Presentation {
                offer_explanations: true,
                variable_hints: false,
                trace_inline: false,
                confirm_risky: true,
                prefer_dense: false,
            },
            ExperienceProfile::Expert => Presentation {
                offer_explanations: true,
                variable_hints: false,
                trace_inline: false,
                confirm_risky: false,
                prefer_dense: true,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_is_the_default_and_names_round_trip() {
        assert_eq!(ExperienceProfile::default(), ExperienceProfile::Standard);
        for p in ExperienceProfile::ALL {
            assert_eq!(ExperienceProfile::from_id(p.id()), p);
        }
        assert_eq!(
            ExperienceProfile::from_id("𝔧unk"),
            ExperienceProfile::Standard
        );
        assert_eq!(ExperienceProfile::from_id(""), ExperienceProfile::Standard);
    }

    #[test]
    fn explanations_stay_reachable_for_every_profile() {
        // An engineer must be able to justify a result to a client under any profile.
        for p in ExperienceProfile::ALL {
            assert!(p.presentation().offer_explanations, "{p:?}");
        }
    }

    #[test]
    fn only_learning_pushes_hints_and_only_expert_drops_confirmations() {
        for p in ExperienceProfile::ALL {
            let v = p.presentation();
            assert_eq!(
                v.variable_hints || v.trace_inline,
                p == ExperienceProfile::Learning
            );
            assert_eq!(!v.confirm_risky, p == ExperienceProfile::Expert);
        }
    }
}
