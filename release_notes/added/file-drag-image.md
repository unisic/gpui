gpui: Add `FileDragPaths::with_image` to show a `DragImage` under the pointer while a file
drag promoted to the platform is outside the window, on Wayland, Windows and macOS. X11 keeps
the generic icon.
