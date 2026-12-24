// SPDX-License-Identifier: MIT
//! The icon of the app's windows, which Windows also shows in the taskbar and in Alt+Tab.

#[cfg(windows)]
pub(crate) use system::show;

use crate::Pixels;

/// The picture the way Windows reads an icon from memory: a bitmap header with twice the height,
/// the rows from the bottom up in BGRA, and an empty mask, because the opacity is in the pixels.
fn bitmap(pixels: &Pixels) -> Vec<u8> {
    let side = pixels.side as u32;
    let mut out = Vec::with_capacity(40 + pixels.rgba.len() * 2);
    out.extend(40u32.to_le_bytes());
    out.extend(side.to_le_bytes());
    out.extend((side * 2).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend([0; 24]);
    for row in pixels.rgba.chunks_exact((pixels.side * 4).max(1)).rev() {
        for pixel in row.chunks_exact(4) {
            if let &[r, g, b, a] = pixel {
                out.extend([b, g, r, a]);
            }
        }
    }
    // One bit per pixel, each row padded to 4 bytes.
    out.resize(out.len() + pixels.side.div_ceil(32) * 4 * pixels.side, 0);
    out
}

#[cfg(windows)]
#[allow(unsafe_code)]
mod system {
    use std::io;
    use std::sync::{Mutex, PoisonError};

    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateIconFromResourceEx, DestroyIcon, EnumWindows, GetClassNameW, GetSystemMetrics,
        GetWindowThreadProcessId, SendMessageW, HICON, ICON_BIG, ICON_SMALL, LR_DEFAULTCOLOR,
        SM_CXICON, SM_CXSMICON, WM_SETICON,
    };

    use crate::{AppIcon, Style};

    /// The two icons the windows are using, as addresses, to free them once they are replaced.
    static IN_USE: Mutex<[isize; 2]> = Mutex::new([0; 2]);

    pub(crate) fn show(icon: &AppIcon, style: Style) -> io::Result<()> {
        // SAFETY: plain reads of the system's icon sizes.
        let sizes = unsafe { [GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CXSMICON)] };
        let [big, small] = sizes.map(|size| create(icon, style, size));
        let new = [big? as isize, small? as isize];
        let mut in_use = IN_USE.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: `each_window` only reads `new`, which outlives the call.
        unsafe { EnumWindows(Some(each_window), std::ptr::from_ref(&new) as LPARAM) };
        for old in std::mem::replace(&mut *in_use, new) {
            if old != 0 {
                // SAFETY: made by `create`, and every window now uses its replacement.
                unsafe { DestroyIcon(old as HICON) };
            }
        }
        Ok(())
    }

    fn create(icon: &AppIcon, style: Style, size: i32) -> io::Result<HICON> {
        let side = usize::try_from(size).unwrap_or(32).clamp(16, 256);
        let pixels = icon
            .pixels(style, side)
            .ok_or_else(|| io::Error::other("the icon could not be read"))?;
        let bits = super::bitmap(&pixels);
        let length = u32::try_from(bits.len()).map_err(io::Error::other)?;
        let side = side as i32;
        // SAFETY: `bits` is a whole icon image of `length` bytes that Windows copies.
        let made = unsafe {
            CreateIconFromResourceEx(
                bits.as_ptr(),
                length,
                1,
                0x0003_0000,
                side,
                side,
                LR_DEFAULTCOLOR,
            )
        };
        if made.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(made)
    }

    unsafe extern "system" fn each_window(hwnd: HWND, icons: LPARAM) -> i32 {
        // SAFETY: `hwnd` is the live window `EnumWindows` passed, `icons` is what `show` passed and
        // the buffers outlive the calls.
        unsafe {
            let mut process = 0;
            GetWindowThreadProcessId(hwnd, &mut process);
            if process != GetCurrentProcessId() {
                return 1;
            }
            let mut class = [0u16; 32];
            let length = GetClassNameW(hwnd, class.as_mut_ptr(), class.len() as i32);
            let class = class.get(..usize::try_from(length).unwrap_or(0));
            // winit's default window class.
            if class.is_some_and(|c| c.iter().copied().eq("Window Class".encode_utf16())) {
                let [big, small] = *(icons as *const [isize; 2]);
                SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big);
                SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small);
            }
        }
        1
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used)]
    mod tests {
        use super::*;

        #[test]
        fn windows_accepts_every_drawing_at_the_sizes_it_asks_for() {
            for app in crate::apps::ALL {
                for size in [16, 20, 24, 32, 48, 64, 256] {
                    let made = create(app, Style::Work, size).unwrap();
                    // SAFETY: just made, and used by no window.
                    assert_ne!(unsafe { DestroyIcon(made) }, 0);
                }
            }
            // Twice, so the first pair is freed.
            show(&crate::apps::LUZ, Style::Face).unwrap();
            show(&crate::apps::LUZ, Style::Work).unwrap();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bitmap_has_the_layout_windows_reads() {
        let pixels = Pixels {
            side: 2,
            rgba: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16],
        };
        let out = bitmap(&pixels);
        assert_eq!(out.len(), 40 + 16 + 8);
        assert_eq!(
            &out[..16],
            [40, 0, 0, 0, 2, 0, 0, 0, 4, 0, 0, 0, 1, 0, 32, 0]
        );
        assert_eq!(&out[40..48], [11, 10, 9, 12, 15, 14, 13, 16]);
        assert_eq!(&out[48..56], [3, 2, 1, 4, 7, 6, 5, 8]);
    }
}
