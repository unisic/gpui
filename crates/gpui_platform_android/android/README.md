# Android example

GPUI's `input` example (`crates/gpui/examples/input.rs`) as an APK, for trying the backend on a
phone or an emulator: drawing, touch, the soft keyboard with composing text, and the clipboard.

The Java classes in `app/src/main/java/dev/gpui/mobile` are the ones the backend calls, copied
unchanged from gpui-mobile's example app at revision 5fd54f4 (Apache-2.0).

From the repository root, with the Android SDK and NDK installed, `cargo-ndk`, the Rust target
`aarch64-linux-android` (or `x86_64-linux-android` and `-t x86_64` for an emulator), and Gradle
9.3 or newer:

    cargo ndk -t arm64-v8a -P 26 -o crates/gpui_platform_android/android/app/src/main/jniLibs \
        build -p gpui_platform_android --example android_input
    gradle -p crates/gpui_platform_android/android assembleDebug
    adb install -r crates/gpui_platform_android/android/app/build/outputs/apk/debug/app-debug.apk
    adb logcat -s gpui-android
