//! Keeps a maximized window clear of the taskbar.
//!
//! Windows sizes a maximize by the frame the window's styles describe. Without `WS_CAPTION` that
//! is the whole monitor, and the shell takes a window without a caption that covers its monitor
//! for a full-screen app: it drops the taskbar's backdrop, and an auto-hidden taskbar no longer
//! comes back when the pointer reaches its edge.

/// `[left, top, right, bottom]` in desktop pixels, right and bottom exclusive.
pub(crate) type Edges = [i32; 4];

/// How far a maximized window's sizing border can reach past its monitor. Further out it is being
/// dragged, not maximized in place.
const FRAME: i32 = 64;

/// Where a maximized window at `window` belongs, or `None` when it is fine as it is.
///
/// A taskbar that takes room from `work` gets that room, with the window's sizing border still off
/// the work area. An auto-hidden one takes none, so on its edge (`hidden`) the window stops one
/// pixel short of the monitor. Both leave the window not covering the monitor, so asking again
/// changes nothing.
pub(crate) fn clear(
    window: Edges,
    monitor: Edges,
    work: Edges,
    hidden: [bool; 4],
) -> Option<Edges> {
    // How far each edge of `window` is past the same edge of `monitor`.
    let past = [
        monitor[0].checked_sub(window[0])?,
        monitor[1].checked_sub(window[1])?,
        window[2].checked_sub(monitor[2])?,
        window[3].checked_sub(monitor[3])?,
    ];
    if past.iter().any(|p| !(0..=FRAME).contains(p)) {
        return None;
    }
    // The most any edge reaches: one already moved in for a taskbar reaches less.
    let border = past.into_iter().max()?;
    let mut out = window;
    if work != monitor {
        if work[0] >= work[2] || work[1] >= work[3] {
            return None;
        }
        out = [
            work[0].checked_sub(border)?,
            work[1].checked_sub(border)?,
            work[2].checked_add(border)?,
            work[3].checked_add(border)?,
        ];
    } else {
        for (edge, slot) in out.iter_mut().enumerate() {
            if hidden[edge] {
                let inward = if edge < 2 { 1 } else { -1 };
                *slot = monitor[edge].checked_add(inward)?;
            }
        }
    }
    (out != window && out[0] < out[2] && out[1] < out[3]).then_some(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // a failing test should fail loudly
mod tests {
    use super::*;

    const MONITOR: Edges = [0, 0, 1920, 1080];
    const NONE: [bool; 4] = [false; 4];

    #[test]
    fn a_taskbar_on_any_edge_keeps_its_room() {
        let window = [-8, -8, 1928, 1088];
        for (work, wanted) in [
            ([0, 0, 1920, 1032], [-8, -8, 1928, 1040]),
            ([0, 48, 1920, 1080], [-8, 40, 1928, 1088]),
            ([62, 0, 1920, 1080], [54, -8, 1928, 1088]),
            ([0, 0, 1858, 1080], [-8, -8, 1866, 1088]),
        ] {
            assert_eq!(clear(window, MONITOR, work, NONE), Some(wanted));
        }
    }

    #[test]
    fn a_correction_settles_at_once() {
        for border in [0, 8, 16, 32] {
            let monitor = [-2560, -1440, 0, 0];
            let work = [-2560, -1440, 0, -60];
            let window = [-2560 - border, -1440 - border, border, border];
            let first = clear(window, monitor, work, NONE).unwrap();
            assert_eq!(first[3], -60 + border);
            assert_eq!(clear(first, monitor, work, NONE), None);
        }
        // Thinner than the border, so the window still reaches past the monitor there.
        let thin = [0, 0, 1920, 1078];
        let first = clear([-8, -8, 1928, 1088], MONITOR, thin, NONE).unwrap();
        assert_eq!(first, [-8, -8, 1928, 1086]);
        assert_eq!(clear(first, MONITOR, thin, NONE), None);
    }

    #[test]
    fn an_auto_hidden_taskbar_keeps_a_pixel_of_its_edge() {
        let window = [-8, -8, 1928, 1088];
        let bottom = [false, false, false, true];
        let trimmed = clear(window, MONITOR, MONITOR, bottom).unwrap();
        assert_eq!(trimmed, [-8, -8, 1928, 1079]);
        assert_eq!(clear(trimmed, MONITOR, MONITOR, bottom), None);
        let left = [true, false, false, false];
        assert_eq!(
            clear(window, MONITOR, MONITOR, left),
            Some([1, -8, 1928, 1088])
        );
        assert_eq!(clear(window, MONITOR, MONITOR, NONE), None);
    }

    #[test]
    fn a_window_that_is_moving_or_smaller_is_left_alone() {
        let work = [0, 0, 1920, 1032];
        assert_eq!(clear([200, 100, 2120, 1180], MONITOR, work, NONE), None);
        assert_eq!(clear([-500, -8, 1928, 1088], MONITOR, work, NONE), None);
        assert_eq!(clear([0, 0, 960, 1032], MONITOR, work, NONE), None);
        assert_eq!(clear([i32::MIN, 0, i32::MAX, 0], MONITOR, work, NONE), None);
    }
}
