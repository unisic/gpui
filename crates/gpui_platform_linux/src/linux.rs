mod dispatcher;
mod display_connection;
mod keyboard;
mod platform;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod power;
mod system_notifications;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod text_system;
#[cfg(feature = "wayland")]
mod wayland;
#[cfg(feature = "x11")]
mod x11;

#[cfg(any(feature = "wayland", feature = "x11"))]
mod xdg_desktop_portal;

pub(crate) use dispatcher::*;
pub(crate) use display_connection::{Backend, DisplayConnection, select_backend};
pub(crate) use keyboard::*;
pub(crate) use platform::*;
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) use text_system::*;
#[cfg(feature = "wayland")]
pub(crate) use wayland::*;
#[cfg(feature = "x11")]
pub(crate) use x11::*;

use std::rc::Rc;

use gpui::WindowingModes;

/// An xdg-activation token from elsewhere, such as a notification server's
/// `ActivationToken` signal, for the next window activation; the latest wins, used once.
static NEXT_ACTIVATION_TOKEN: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// Makes the next window activation on Wayland use `token` instead of requesting its own, so
/// the compositor treats the raise as one the user asked for. Pass the token a notification
/// server sends when the user clicks a notification. X11 ignores it.
pub fn set_next_activation_token(token: String) {
    *NEXT_ACTIVATION_TOKEN
        .lock()
        .unwrap_or_else(|error| error.into_inner()) = Some(token);
}

#[cfg(feature = "wayland")]
pub(crate) fn take_next_activation_token() -> Option<String> {
    NEXT_ACTIVATION_TOKEN
        .lock()
        .unwrap_or_else(|error| error.into_inner())
        .take()
}

/// The icon [`set_window_icon`] gave: square BGRA images and their edge in pixels.
static WINDOW_ICON: std::sync::OnceLock<Vec<(u32, Vec<u8>)>> = std::sync::OnceLock::new();

/// Gives every window opened from now on this icon, as square images of several sizes: each
/// is its edge in pixels and its pixels as premultiplied BGRA, row by row. On Wayland it goes
/// through xdg-toplevel-icon, so window switchers and taskbars show it even when no desktop file
/// matches the app id, as for a launcher an AppImage manager renamed. The first call wins.
/// X11 ignores it.
pub fn set_window_icon(images: Vec<(u32, Vec<u8>)>) {
    let _ = WINDOW_ICON.set(images);
}

#[cfg(feature = "wayland")]
pub(crate) fn window_icon() -> Option<&'static [(u32, Vec<u8>)]> {
    WINDOW_ICON.get().map(Vec::as_slice)
}

/// Returns the default platform implementation for the current OS.
///
/// A windowed platform connects to the display server the process environment names, or starts
/// headless when it names none, and can switch between those modes later. A headless platform
/// stays headless.
pub fn current_platform(headless: bool) -> Rc<dyn gpui::Platform> {
    if headless || std::env::var_os("GPUI_HEADLESS").is_some() {
        linux_platform(WindowingModes::HEADLESS)
    } else {
        linux_platform(WindowingModes::all())
    }
}

/// Returns a platform for `gpui::VisualTestAppContext`, already connected to a display server.
///
/// # Panics
///
/// Panics if the process environment names no supported display server or it can't be reached.
#[cfg(feature = "test-support")]
pub fn visual_test_platform() -> Rc<dyn gpui::Platform> {
    Rc::new(LinuxPlatform::connected_for_visual_test())
}

/// Returns a platform that may switch among `allowed_modes`.
///
/// It starts windowed in the process's own environment, or headless if that names no allowed
/// display server. Set another initial mode with [`gpui::Application::with_windowing`].
pub fn linux_platform(allowed_modes: WindowingModes) -> Rc<dyn gpui::Platform> {
    Rc::new(LinuxPlatform::new(allowed_modes))
}
