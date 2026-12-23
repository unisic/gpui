//! GPUI's `input` example as an Android app: a text field with an input handler, so the soft
//! keyboard, composing text, the clipboard and touch selection run through the real paths.
//! `android/README.md` says how to build and install it.
#![cfg(target_os = "android")]

#[path = "../../gpui/examples/input.rs"]
#[allow(dead_code)]
mod input;

use android_activity::AndroidApp;

#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    gpui_platform_android::android::jni::install_panic_hook();
    gpui_platform_android::android::jni::init_platform(&app);
    input::run_example();
}
