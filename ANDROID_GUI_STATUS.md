# Cogdesk Android GUI status

## Direction

Cogdesk now has a separate Rust-native graphical application crate at
`crates/cogdesk-mobile`. The existing Ratatui terminal application remains
unchanged.

The graphical shell uses egui/eframe. Eframe supports Android through Winit's
NativeActivity backend. NativeActivity avoids Java and Kotlin application code.
The Android package metadata sets API 24 as the minimum Android version.

## Current implementation

- Added a separate mobile GUI crate.
- Added touch-friendly navigation for all eight Cogdesk sections.
- Added initial Home, Files, CogShell, Storage, Settings, Apps, System,
  and Themes screens.
- Added an Android NativeActivity entry point.
- Kept the existing terminal application intact.

## Not complete yet

The screens are an initial UI scaffold. They do not yet call CogFS.
File operations, command execution, storage metrics, preference persistence,
and full Android system information still need backend integration.
Android permissions and scoped storage behavior also need implementation.
No APK has been built or device-tested yet.

## Build direction

Build the Android shared library for supported ABIs, then package and sign
the APK with Android build tools. Keep API 24 as the minimum target.
Test installation and touch behavior on Android 7 and newer devices.

## References

- Eframe Android example:
  https://github.com/emilk/egui/tree/main/examples/hello_android
- Winit Android platform guide:
  https://docs.rs/winit/latest/winit/platform/android/index.html
