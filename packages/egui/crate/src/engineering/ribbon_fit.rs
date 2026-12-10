// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a ribbon row fits its room: which groups stay whole, which fold into one button and
//! which go to the » menu. Pure arithmetic, so apps and tests share one rule.
//!
//! The rule, in order: when every group fits, all stay whole. Otherwise groups fold into a
//! single button from the last to the first (a pinned group, such as the one that leaves the
//! mode, never folds). When even folded groups do not fit, the last ones go to the » menu and
//! the row keeps [`MORE_ROOM`] for its button. A pinned group always has its room.

/// The width of a group folded into one button.
pub const FOLDED_WIDTH: f32 = 72.0;
/// The room the » button takes when some group is in its menu.
pub const MORE_ROOM: f32 = 40.0;
/// The gap between two groups.
pub const GAP: f32 = 1.0;

/// A group as the row describes it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Group {
    /// Its width when whole.
    pub width: f32,
    /// It never folds and never goes to the » menu (the group that leaves the mode).
    pub pinned: bool,
}

/// What becomes of one group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Whole,
    Folded,
    /// In the » menu.
    Menu,
}

/// The plan for a row: one [`Form`] per group, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub forms: Vec<Form>,
}

impl Plan {
    /// The » button is needed.
    pub fn has_menu(&self) -> bool {
        self.forms.contains(&Form::Menu)
    }
}

fn width_of(groups: &[Group], forms: &[Form]) -> f32 {
    let mut shown = 0usize;
    let mut sum = 0.0;
    for (g, f) in groups.iter().zip(forms) {
        match f {
            Form::Whole => sum += g.width.max(0.0),
            Form::Folded => sum += FOLDED_WIDTH,
            Form::Menu => continue,
        }
        shown += 1;
    }
    let gaps = shown.saturating_sub(1) as f32 * GAP;
    let more = if forms.contains(&Form::Menu) { MORE_ROOM } else { 0.0 };
    sum + gaps + more
}

/// Plans `groups` into `room` points. A non-finite or negative room counts as none.
pub fn fit(groups: &[Group], room: f32) -> Plan {
    let room = if room.is_finite() { room.max(0.0) } else { 0.0 };
    let mut forms = vec![Form::Whole; groups.len()];
    // Fold from the last group backwards.
    for i in (0..groups.len()).rev() {
        if width_of(groups, &forms) <= room {
            return Plan { forms };
        }
        if !groups[i].pinned {
            forms[i] = Form::Folded;
        }
    }
    // Still too wide: send the folded groups to the menu, last first.
    for i in (0..groups.len()).rev() {
        if width_of(groups, &forms) <= room {
            break;
        }
        if !groups[i].pinned {
            forms[i] = Form::Menu;
        }
    }
    Plan { forms }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(width: f32) -> Group {
        Group { width, pinned: false }
    }

    #[test]
    fn everything_whole_when_it_fits() {
        let plan = fit(&[g(100.0), g(100.0)], 201.0);
        assert_eq!(plan.forms, [Form::Whole, Form::Whole]);
        assert!(!plan.has_menu());
    }

    #[test]
    fn the_last_group_folds_first() {
        let plan = fit(&[g(200.0), g(200.0), g(200.0)], 200.0 + 200.0 + FOLDED_WIDTH + 2.0);
        assert_eq!(plan.forms, [Form::Whole, Form::Whole, Form::Folded]);
    }

    #[test]
    fn folded_groups_go_to_the_menu_when_they_still_do_not_fit() {
        let plan = fit(&[g(200.0), g(200.0), g(200.0)], 150.0);
        assert_eq!(plan.forms, [Form::Folded, Form::Menu, Form::Menu]);
        assert!(plan.has_menu());
    }

    #[test]
    fn a_pinned_group_never_folds_or_leaves() {
        let groups = [g(200.0), g(200.0), Group { width: 90.0, pinned: true }];
        let plan = fit(&groups, 10.0);
        assert_eq!(plan.forms[2], Form::Whole);
        assert_eq!(plan.forms[1], Form::Menu);
    }

    #[test]
    fn hostile_room_does_not_panic() {
        for room in [f32::NAN, f32::INFINITY, -5.0, 0.0] {
            let _ = fit(&[g(10.0), g(f32::NAN)], room);
        }
        assert!(fit(&[], 100.0).forms.is_empty());
    }
}
