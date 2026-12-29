mod dispatcher;
mod display_connection;
mod keyboard;
mod platform;
#[cfg(any(feature = "wayland", feature = "x11"))]
mod power;
mod system_notifications;
#[cfg(feature = "text-system")]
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
#[cfg(feature = "text-system")]
pub(crate) use text_system::*;
#[cfg(feature = "wayland")]
pub(crate) use wayland::*;
#[cfg(feature = "x11")]
pub(crate) use x11::*;

use std::rc::Rc;

use gpui::WindowingModes;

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

/// The `PinchEvent::delta` of a step from `previous` to `scale`, both relative
/// to the start of the gesture. Applications multiply their zoom by `1 + delta`,
/// so it is a ratio: differences would compound past the scale of the fingers.
#[cfg(any(feature = "wayland", feature = "x11"))]
pub(crate) fn pinch_delta(previous: f32, scale: f32) -> f32 {
    if previous > 0. {
        scale / previous - 1.
    } else {
        0.
    }
}

#[cfg(all(test, any(feature = "wayland", feature = "x11")))]
mod tests {
    #[test]
    fn pinch_steps_multiply_to_the_scale_of_the_gesture() {
        for target in [2., 0.5_f32] {
            let mut previous = 1.;
            let mut zoom = 1.;
            for step in 1..=10 {
                let scale = 1. + (target - 1.) * step as f32 / 10.;
                zoom *= 1. + super::pinch_delta(previous, scale);
                previous = scale;
            }
            assert!((zoom - target).abs() < 1e-5, "{zoom} instead of {target}");
        }
        assert_eq!(super::pinch_delta(0., 1.5), 0.);
    }
}
