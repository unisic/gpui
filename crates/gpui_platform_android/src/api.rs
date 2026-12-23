//! The public helpers for what GPUI's platform traits do not cover: the system
//! bars, the soft keyboard's kind, haptic feedback, and text typed while no GPUI
//! input is focused.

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

/// The kind of haptic feedback to play.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapticFeedback {
    /// A light tap, for a small confirmation such as a toggle.
    Light,
    /// A firmer tap, for starting or ending a gesture.
    Medium,
    /// A long-press pulse, for a destructive or important act.
    Heavy,
    /// A faint tick, for moving between choices.
    Selection,
}

/// Plays `feedback` through the activity's view. It follows the user's touch-feedback
/// setting and needs no `VIBRATE` permission.
pub fn haptic_feedback(feedback: HapticFeedback) {
    android::jni::perform_haptic_feedback(feedback);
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
