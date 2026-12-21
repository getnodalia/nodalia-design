// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a ribbon row fits its room. Pure arithmetic, so apps and tests share one rule and the
//! result depends only on the room (no state from earlier frames, so it never flickers).
//!
//! Giving up as little as it takes, one small step at a time:
//! 1. buttons narrow from their measured width towards their minimum;
//! 2. groups hand their last buttons to their own drop-down, the group showing the most first
//!    (the rightmost of equals), down to one button, which is the group folded;
//! 3. the last groups go to the » menu, which takes [`MORE_ROOM`], and room that frees returns
//!    to the groups left.
//!
//! A pinned group (the one that leaves the mode) keeps its buttons whole and stays on the row.

/// The width of a folded group: one button.
pub const FOLDED_WIDTH: f32 = 72.0;
/// The room the » button takes while some group is in its menu.
pub const MORE_ROOM: f32 = 40.0;
/// The gap after each group (its separator).
pub const GROUP_GAP: f32 = 1.0;
/// The gap between two buttons, and the group's own padding.
pub const BUTTON_GAP: f32 = 6.0;
const GROUP_PADDING: f32 = 8.0;
/// How far, in points, a button may narrow below its measured width before the minimum stops it.
const MAX_NARROWING: usize = 64;

/// A button's width: measured, and the least it may narrow to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Button {
    pub width: f32,
    pub min_width: f32,
}

/// A group as the row describes it.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub buttons: Vec<Button>,
    /// It never narrows, folds or leaves the row.
    pub pinned: bool,
}

/// How a group is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// Its first `shown` buttons; the group's drop-down lists every command.
    Buttons,
    /// One button that opens the group's drop-down.
    Folded,
    /// In the » menu.
    Menu,
}

/// What becomes of one group.
#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub form: Form,
    pub shown: usize,
    /// The fitted width of each button.
    pub widths: Vec<f32>,
}

impl Plan {
    fn whole(group: &Group) -> Self {
        Self {
            form: Form::Buttons,
            shown: group.buttons.len(),
            widths: group.buttons.iter().map(|b| clean(b.width)).collect(),
        }
    }

    fn menu() -> Self {
        Self {
            form: Form::Menu,
            shown: 0,
            widths: Vec::new(),
        }
    }

    /// The group's width on the row (0 in the » menu).
    pub fn width(&self) -> f32 {
        match self.form {
            Form::Menu => 0.0,
            Form::Folded => FOLDED_WIDTH,
            Form::Buttons => group_width(self.widths.get(..self.shown).unwrap_or_default()),
        }
    }
}

fn clean(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

/// A group's width with these button widths.
pub fn group_width(buttons: &[f32]) -> f32 {
    (buttons.iter().sum::<f32>()
        + buttons.len().saturating_sub(1) as f32 * BUTTON_GAP
        + GROUP_PADDING)
        .max(FOLDED_WIDTH)
}

fn used(plans: &[Plan]) -> f32 {
    plans
        .iter()
        .filter(|p| p.form != Form::Menu)
        .map(|p| p.width() + GROUP_GAP)
        .sum()
}

/// Steps 1 and 2: every group on the row, or `None` when even one button each does not fit.
fn shrink(groups: &[Group], room: f32) -> Option<Vec<Plan>> {
    let mut plans: Vec<Plan> = groups.iter().map(Plan::whole).collect();
    if used(&plans) <= room {
        return Some(plans);
    }
    for cut in 1..=MAX_NARROWING {
        for ((plan, group), _) in plans.iter_mut().zip(groups).zip(0..) {
            if group.pinned {
                continue;
            }
            for (width, button) in plan.widths.iter_mut().zip(&group.buttons) {
                *width = (clean(button.width) - cut as f32).max(clean(button.min_width));
            }
        }
        if used(&plans) <= room {
            return Some(plans);
        }
    }
    while used(&plans) > room {
        let pick = plans
            .iter()
            .zip(groups)
            .enumerate()
            .filter(|(_, (p, g))| {
                !g.pinned && p.form == Form::Buttons && (p.shown > 1 || p.width() > FOLDED_WIDTH)
            })
            .max_by(|(i, (a, _)), (j, (b, _))| a.shown.cmp(&b.shown).then(i.cmp(j)))
            .map(|(i, _)| i);
        let plan = plans.get_mut(pick?)?;
        plan.shown = plan.shown.saturating_sub(1).max(1);
        if plan.shown == 1 {
            plan.form = Form::Folded;
        }
    }
    Some(plans)
}

/// Plans `groups` into `room` points. A non-finite room counts as none. Nothing is dropped:
/// what leaves the row is in the » menu.
pub fn fit(groups: &[Group], room: f32) -> Vec<Plan> {
    let room = if room.is_finite() { room } else { 0.0 };
    if let Some(plans) = shrink(groups, room) {
        return plans;
    }
    for kept in (0..groups.len()).rev() {
        // A pinned group cannot go to the menu: keep every group up to the last pinned one.
        if groups.iter().skip(kept).any(|g| g.pinned) {
            continue;
        }
        if let Some(mut plans) = shrink(groups.get(..kept).unwrap_or_default(), room - MORE_ROOM) {
            plans.extend(groups.iter().skip(kept).map(|_| Plan::menu()));
            return plans;
        }
    }
    groups
        .iter()
        .map(|g| {
            if g.pinned {
                Plan::whole(g)
            } else {
                Plan::menu()
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(n: usize) -> Group {
        Group {
            buttons: vec![
                Button {
                    width: 70.0,
                    min_width: 54.0
                };
                n
            ],
            pinned: false,
        }
    }

    fn row(plans: &[Plan]) -> f32 {
        used(plans)
    }

    #[test]
    fn everything_whole_when_it_fits() {
        let groups = [group(3), group(2)];
        let plans = fit(&groups, 10_000.0);
        assert!(plans.iter().all(|p| p.form == Form::Buttons));
        assert_eq!(plans[0].shown, 3);
        assert_eq!(plans[0].widths, vec![70.0; 3]);
    }

    #[test]
    fn buttons_narrow_before_anything_leaves() {
        let groups = [group(4)];
        let whole = row(&fit(&groups, 10_000.0));
        let plans = fit(&groups, whole - 20.0);
        assert_eq!(plans[0].form, Form::Buttons);
        assert_eq!(plans[0].shown, 4);
        assert!(plans[0].widths.iter().all(|w| *w < 70.0 && *w >= 54.0));
        assert!(row(&plans) <= whole - 20.0);
    }

    #[test]
    fn the_group_showing_most_gives_up_a_button_first() {
        let groups = [group(5), group(3)];
        let narrowest: f32 = groups
            .iter()
            .map(|g| group_width(&vec![54.0; g.buttons.len()]) + GROUP_GAP)
            .sum();
        let plans = fit(&groups, narrowest - 10.0);
        assert_eq!((plans[0].shown, plans[1].shown), (4, 3));
    }

    #[test]
    fn a_group_down_to_one_button_is_folded() {
        let groups = [group(2)];
        let plans = fit(&groups, FOLDED_WIDTH + GROUP_GAP + 1.0);
        assert_eq!(plans[0].form, Form::Folded);
        assert_eq!(plans[0].width(), FOLDED_WIDTH);
    }

    #[test]
    fn last_groups_go_to_the_menu_and_free_room_returns() {
        let groups = [group(3), group(3), group(3)];
        let room = 2.0 * (FOLDED_WIDTH + GROUP_GAP) + MORE_ROOM + 5.0;
        let plans = fit(&groups, room);
        assert_eq!(plans[2].form, Form::Menu);
        assert!(plans[0].form != Form::Menu);
        assert!(row(&plans) + MORE_ROOM <= room);
    }

    #[test]
    fn a_pinned_group_stays_whole_on_the_row() {
        let mut exit = group(1);
        exit.pinned = true;
        let groups = [group(4), group(4), exit];
        let plans = fit(&groups, 150.0);
        assert_eq!(plans[2].form, Form::Buttons);
        assert_eq!(plans[2].widths, vec![70.0]);
        assert_eq!(plans[1].form, Form::Menu);
    }

    #[test]
    fn hostile_input_does_not_panic() {
        let weird = Group {
            buttons: vec![Button {
                width: f32::NAN,
                min_width: f32::INFINITY,
            }],
            pinned: false,
        };
        for room in [f32::NAN, f32::INFINITY, -5.0, 0.0] {
            let _ = fit(&[weird.clone(), group(0)], room);
        }
        assert!(fit(&[], 100.0).is_empty());
    }
}
