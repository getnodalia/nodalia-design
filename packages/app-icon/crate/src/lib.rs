// SPDX-License-Identifier: MIT
//! The icon of a Nodalia app, in the three styles a person can choose in Preferences.
//!
//! Every app is drawn three times: its historical figure's face ([`Style::Face`], the official one,
//! which is also the icon the packages install), what the figure made ([`Style::Work`]) and the
//! object of the trade ([`Style::Piece`]).
//!
//! An egui app uses [`Chooser`] (feature `egui`): load it before the window opens, start it on the
//! first frame and draw it in Preferences. Any other app reads [`preference`], calls
//! [`show_in_system`] at start and when the choice changes, and draws its own control with
//! [`AppIcon::png`] and [`texts`].
//!
//! What each system lets a running app change:
//!
//! - **Linux and the BSDs**: the window's icon, and the app menu and the dock for good, through the
//!   person's own copy of the desktop entry ([`desktop`]).
//! - **macOS**: the Dock tile while the app is open. The bundle is never touched, because changing
//!   it breaks its signature.
//! - **Windows**: the window and the taskbar while the app is open.

pub mod apps;
#[cfg(feature = "egui")]
mod chooser;
#[cfg(all(unix, any(test, not(target_os = "macos"))))]
pub mod desktop;
#[cfg(target_os = "macos")]
mod dock;
mod pixels;
pub mod preference;
mod texts;
#[cfg(any(windows, test))]
mod win;

#[cfg(feature = "egui")]
pub use chooser::{installed, preferences, texture, Chooser};
pub use pixels::Pixels;
pub use texts::{texts, Texts};

/// The three drawings every app has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Style {
    /// The figure's face. The official icon.
    #[default]
    Face,
    /// What the figure made.
    Work,
    /// The object of the trade.
    Piece,
}

impl Style {
    pub const ALL: [Self; 3] = [Self::Face, Self::Work, Self::Piece];

    /// The name the choice is saved under.
    pub fn key(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Face => "face",
            Self::Piece => "piece",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|style| style.key() == key)
    }
}

/// One app's three icons, as 512 px PNG files. The apps' own are in [`apps`].
#[derive(Clone, Copy, Debug)]
pub struct AppIcon {
    /// The app's machine name, such as `lienzo`.
    pub id: &'static str,
    /// The id of its windows and its desktop entry, such as `dev.danielmiguelt.Lienzo`.
    pub app_id: &'static str,
    work: &'static [u8],
    face: &'static [u8],
    piece: &'static [u8],
}

impl AppIcon {
    /// The drawing as a 512 px PNG file, for toolkits that load images themselves.
    pub fn png(&self, style: Style) -> &'static [u8] {
        match style {
            Style::Work => self.work,
            Style::Face => self.face,
            Style::Piece => self.piece,
        }
    }

    /// The drawing as pixels, `side` by `side`.
    pub fn pixels(&self, style: Style, side: usize) -> Option<Pixels> {
        Some(Pixels::decode(self.png(style))?.resized(side))
    }

    /// The drawing as a Linux desktop shows it, a 512 px PNG file: with the margin and the soft
    /// shadow of the icons the packages install, so it is the size of its neighbours in the dock.
    pub fn desktop_png(&self, style: Style) -> Option<Vec<u8>> {
        self.desktop_pixels(style)?.encoded()
    }

    pub(crate) fn desktop_pixels(&self, style: Style) -> Option<Pixels> {
        Some(self.pixels(style, 448)?.on_the_desktop())
    }
}

/// Shows `style` wherever this system lets the running app do it (see the crate's documentation).
/// Call it at every start, once there is a window, and when the choice changes. On macOS and
/// Windows it has to be called from the thread that owns the window.
///
/// # Errors
/// When the system refuses, or the person's desktop entry cannot be written.
pub fn show_in_system(icon: &AppIcon, style: Style) -> std::io::Result<()> {
    #[cfg(all(unix, not(target_os = "macos")))]
    if let Some(dirs) = desktop::Dirs::from_env() {
        desktop::show(&dirs, icon, style)?;
    }
    #[cfg(target_os = "macos")]
    dock::show(icon, style)?;
    #[cfg(windows)]
    win::show(icon, style)?;
    #[cfg(not(any(unix, windows)))]
    let _ = (icon, style);
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn every_app_has_three_different_drawings_that_decode() {
        assert_eq!(apps::ALL.len(), 28);
        for app in apps::ALL {
            for style in Style::ALL {
                let pixels = Pixels::decode(app.png(style)).unwrap();
                assert_eq!(pixels.side, 512, "{} {style:?}", app.id);
                // The corners of the tile are clear and its middle is not.
                assert_eq!(pixels.rgba[3], 0, "{} {style:?}", app.id);
                assert_eq!(pixels.rgba[(256 * 512 + 256) * 4 + 3], 255, "{}", app.id);
            }
            assert_ne!(app.work, app.face);
            assert_ne!(app.work, app.piece);
            assert_ne!(app.face, app.piece);
        }
    }

    #[test]
    fn style_keys_round_trip() {
        for style in Style::ALL {
            assert_eq!(Style::from_key(style.key()), Some(style));
        }
        assert_eq!(Style::from_key("Face"), None);
        assert_eq!(Style::default(), Style::Face);
    }
}
