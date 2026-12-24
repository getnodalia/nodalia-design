// SPDX-License-Identifier: MIT
//! The Dock tile of the running app.

#![allow(unsafe_code)]

use std::io;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSApplication, NSBitmapImageRep, NSColorSpace, NSDeviceRGBColorSpace, NSImage,
};
use objc2_foundation::NSSize;

use crate::{AppIcon, Style};

/// Apple's grid: an 824 px tile on a 1024 px canvas, here around the 512 px drawing.
const CANVAS: usize = 636;

/// Whether the tile shows something other than the bundle's icon.
static CHANGED: AtomicBool = AtomicBool::new(false);

pub(crate) fn show(icon: &AppIcon, style: Style) -> io::Result<()> {
    let main = MainThreadMarker::new().ok_or_else(|| io::Error::other("not on the main thread"))?;
    // The bundle's icon follows the system's look (tinted, dark), so it is never drawn over.
    if style == Style::default() {
        if CHANGED.swap(false, Relaxed) {
            // SAFETY: AppKit documents nil as "back to the bundle's icon".
            unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(None) };
        }
        return Ok(());
    }
    let image =
        image(icon, style).ok_or_else(|| io::Error::other("the icon could not be drawn"))?;
    // SAFETY: a complete image, on the main thread.
    unsafe { NSApplication::sharedApplication(main).setApplicationIconImage(Some(&image)) };
    CHANGED.store(true, Relaxed);
    Ok(())
}

/// Built from pixels and not from the PNG: some libraries bring their own libpng into the process,
/// and AppKit crashes when it finds that one.
fn image(icon: &AppIcon, style: Style) -> Option<objc2::rc::Retained<NSImage>> {
    let pixels = icon.pixels(style, 512)?.framed(CANVAS);
    let side = isize::try_from(CANVAS).ok()?;
    // SAFETY: no planes are passed, so AppKit allocates `side * 4 * side` bytes itself.
    let picture = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            side,
            side,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            side * 4,
            32,
        )
    }?;
    let data = picture.bitmapData();
    if data.is_null() {
        return None;
    }
    // SAFETY: the buffer just allocated has `pixels.len()` bytes (4 per pixel, no padding).
    unsafe { std::ptr::copy_nonoverlapping(pixels.as_ptr(), data, pixels.len()) };
    // The drawings are sRGB; without this a wide-gamut screen oversaturates them.
    let picture = picture
        .bitmapImageRepByRetaggingWithColorSpace(&NSColorSpace::sRGBColorSpace())
        .unwrap_or(picture);
    let size = NSSize::new(CANVAS as f64, CANVAS as f64);
    let image = NSImage::initWithSize(NSImage::alloc(), size);
    image.addRepresentation(&picture);
    Some(image)
}
