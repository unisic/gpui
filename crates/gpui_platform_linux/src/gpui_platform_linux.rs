#![cfg(any(target_os = "linux", target_os = "freebsd"))]
#![doc = include_str!("../README.md")]

mod linux;

#[cfg(feature = "test-support")]
pub use linux::visual_test_platform;
pub use linux::{current_platform, linux_platform, set_next_activation_token, set_window_icon};
