# gpui_platform_android

The experimental Android backend for [GPUI](https://gpui.rs) connects
`NativeActivity` (through `android-activity`) to GPUI's application lifecycle
and windows, and draws through the shared wgpu renderer on Vulkan. It handles
touch and key input, the soft keyboard through an `InputConnection` proxy, the
system clipboard, and the system file picker.

An app's `android_main` calls `android::jni::init_platform` with its
`AndroidApp`, then starts GPUI through
[gpui_platform](https://crates.io/crates/gpui_platform). The Java helpers the
backend calls belong in the app's APK: `dev.gpui.mobile.GpuiInputActivity` (the
activity, with the input proxy), `GpuiClipboard` and `GpuiPathPicker`, as in
gpui-mobile's example app.

## Origin

The backend comes from
[gpui-mobile](https://github.com/itsbalamurali/gpui-mobile) at revision
5fd54f4, offered under GPL-3.0-or-later, AGPL-3.0-or-later or Apache-2.0, and
used here under Apache-2.0. Its files were changed to build on this
repository's GPUI: the host-driven entry point, the media session, embedded
platform views and the text callback for apps without an input handler were
removed, the fallback atlas gave way to GPUI's, and the newer platform traits
were implemented. The clipboard reads and writes the system clipboard through
`GpuiClipboard`, a change first made in Unisend's copy of gpui-mobile.
