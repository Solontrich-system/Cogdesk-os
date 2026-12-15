# Cogdesk Android GUI status

## Current architecture

Cogdesk's Android interface uses Rust, egui, and eframe. CogFS remains the
filesystem backend. The mobile crate now connects its Files, CogShell, Storage,
Settings, Apps, System, and Themes screens to existing Cogdesk services.

The Android entry point uses Winit's NativeActivity backend. API 24 remains
the minimum Android version. AndroidX is not yet wired into the application.
Do not replace NativeActivity until the eframe Android lifecycle integration
has a tested alternative.

## Build automation

The GitHub Actions workflow now checks three targets:

- Run workspace tests and build the Linux desktop executable.
- Build the Android arm64 release package through cargo-apk2.
- Check and compile the browser crate for WebAssembly.

The workflow uploads build artifacts when each target succeeds. APK output
depends on cargo-apk2 packaging and the Android SDK/NDK setup.

## Android platform integration still required

The Rust application currently uses its native application data root. A full
Android platform integration still needs:

- Android Storage Access Framework import and export.
- Runtime permission handling where Android requires it.
- Lifecycle-aware background work and notification support.
- Android-specific system and storage metrics.
- Device testing across Android versions and screen sizes.

Jetpack integration should remain a thin platform layer. Keep CogFS metadata,
file operations, and application logic in Rust. Use WorkManager for deferrable
jobs and SAF for user-selected shared files.

## Browser limitations

The browser crate remains a separate preview. It does not run native CogFS
or share Android private storage. A persistent browser backend needs a
WebAssembly-compatible storage adapter, such as IndexedDB or OPFS.

## Validation

A successful CI run proves compilation for its configured targets. It does
not prove APK installation, runtime stability, performance, or feature parity.
Test the resulting APK on a physical Android device before release.
