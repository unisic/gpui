//! The public helpers for what GPUI's platform traits do not cover: the system
//! bars, the soft keyboard's kind, and text typed while no GPUI input is focused.

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::android;

/// The color of the status bar's text and icons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusBarContentStyle {
    /// Light content, for dark backgrounds.
    Light,
    /// Dark content, for light backgrounds.
    #[default]
    Dark,
}

/// The look of the status bar and the navigation bar.
///
/// Colors are `0xRRGGBB`; `None` leaves a bar's color as it is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SystemChromeStyle {
    /// The background behind the status bar.
    pub status_bar_color: Option<u32>,
    /// Whether the status bar's text and icons are light or dark.
    pub status_bar_style: StatusBarContentStyle,
    /// The background behind the navigation bar.
    pub navigation_bar_color: Option<u32>,
}

/// Applies `style` to the activity's status and navigation bars.
pub fn set_system_chrome(style: &SystemChromeStyle) {
    android::jni::set_system_chrome(style);
}

/// The kind of soft keyboard to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KeyboardType {
    /// The standard text keyboard.
    #[default]
    Default,
    /// A keyboard for email addresses.
    EmailAddress,
    /// A phone number pad.
    Phone,
    /// Digits only.
    NumberPad,
    /// A keyboard for URLs.
    URL,
    /// Digits and a decimal point.
    Decimal,
}

/// Shows the soft keyboard of the given kind.
pub fn show_keyboard_with_type(keyboard_type: KeyboardType) {
    android::jni::show_keyboard_android(keyboard_type);
}

/// Hides the soft keyboard.
pub fn hide_keyboard() {
    android::jni::hide_keyboard_android();
}

/// Set when text input arrived outside GPUI's invalidator, so the next frame
/// has to render even if nothing else marked the window dirty.
pub(crate) static TEXT_INPUT_DIRTY: AtomicBool = AtomicBool::new(false);

/// Marks text input as waiting and wakes the frame source, which may be
/// paused on an idle screen.
pub(crate) fn mark_text_input_dirty() {
    TEXT_INPUT_DIRTY.store(true, Ordering::Release);
    android::frame_source::wake();
}

type TextInputCallback = Box<dyn FnMut(&str)>;

thread_local! {
    static TEXT_INPUT_CALLBACK: RefCell<Option<TextInputCallback>> = const { RefCell::new(None) };
}

/// Registers the callback that receives soft keyboard text when no GPUI
/// input handler is focused. `None` clears it.
pub fn set_text_input_callback(callback: Option<TextInputCallback>) {
    TEXT_INPUT_CALLBACK.with(|slot| *slot.borrow_mut() = callback);
}

/// Hands `text` to the registered callback. Returns whether one took it.
pub(crate) fn dispatch_text_input(text: &str) -> bool {
    TEXT_INPUT_CALLBACK.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(callback) = slot.as_mut() else {
            return false;
        };
        callback(text);
        mark_text_input_dirty();
        true
    })
}
