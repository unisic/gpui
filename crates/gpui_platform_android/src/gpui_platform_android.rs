//! Native Android platform support for GPUI.
//!
//! This crate connects GPUI to the Android NDK (`NativeActivity`, `ALooper`,
//! `ANativeWindow`), to the JVM through JNI for what the NDK lacks (the input
//! method, the clipboard, system bars), and to Vulkan through the shared wgpu
//! renderer. It owns the application lifecycle, the window surface, touch and
//! key input, the soft keyboard, and safe-area and keyboard insets.
//!
//! The backend comes from gpui-mobile (<https://github.com/itsbalamurali/gpui-mobile>,
//! revision 5fd54f4, used under Apache-2.0), changed to build on this
//! repository's GPUI.

//! The crate is empty on other targets, except under `cfg(test)`, where the
//! platform-independent input and frame pacing logic builds for the host so
//! its tests run without a device.

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "android")]
mod api;
#[cfg(any(test, target_os = "android"))]
pub(crate) mod fling_guard;
#[cfg(any(test, target_os = "android"))]
pub(crate) mod frame_pacer;
#[cfg(target_os = "android")]
pub(crate) mod packages;
#[cfg(target_os = "android")]
pub mod platform_view;

#[cfg(target_os = "android")]
pub use android::{AndroidPlatform, current_platform};
#[cfg(target_os = "android")]
pub use api::*;
