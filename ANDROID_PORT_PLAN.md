# Cogdesk Android Port

## Goal

Port the useful WinRust desktop features into Cogdesk as a Rust-first Android application environment. This is a feature port and independent implementation, not a Windows compatibility layer.

Reference project: https://github.com/Lemxy/WinRust
Reference license: WinRust is dual-licensed under MIT or Apache-2.0. Preserve applicable notices if any source is reused.

## Platform boundary

Cogdesk initially runs as an ordinary Android application. It does not replace Android's kernel, system launcher, system taskbar, system Settings, or protected system files. Those actions require platform or privileged-system integration unavailable to an ordinary app.

Do not download or bundle Android system partitions, firmware images, boot images, vendor files, or proprietary Google components. Use official Android SDK/NDK build tools and documented Android APIs.

## Android replacements for WinRust features

| WinRust feature | Cogdesk Android implementation |
|---|---|
| Topbar / taskbar | egui desktop bar inside Cogdesk |
| Start menu / launcher | Cogdesk application launcher |
| Rust Explorer | CogFS-backed file manager plus Android Storage Access Framework picker |
| NTFS search | Search CogFS and user-authorized document trees; no NTFS/MFT assumptions |
| Task Manager | App-local process/task view and Android-visible system metrics |
| Rust Settings | Cogdesk settings; open Android Settings pages only through supported intents |
| Photo viewer | Rust image viewer using bundled image assets and authorized document URIs |
| Plugins / mods | Signed, versioned Cogdesk packages with explicit capabilities |
| Installer / updater | Cogdesk package manager; verify hashes and signatures before installation |
| Windows services / registry | Replace with Cogdesk configuration and Android-supported service APIs |
| Disk cleaner | App cache and Cogdesk-managed storage cleanup only |

## Initial workspace direction

Keep the existing `cogfs` crate and its storage tests. Split the application into focused crates:

- `cogdesk-core`: shared models, settings, package metadata and application services.
- `cogdesk-ui`: egui/eframe desktop interface.
- `cogdesk-terminal`: existing Ratatui/Crossterm terminal tools.
- `cogdesk-android`: Android entry point and platform integration.
- `cogdesk-packages`: package validation, install, update and removal.

Do not remove Ratatui. Keep it as a terminal mode while egui becomes the graphical interface.

## File reliability rules

1. Put immutable icons, fonts, default themes and sample assets inside the APK or Rust binary.
2. Install each Cogdesk package into Cogdesk-owned app-private storage.
3. Store user data and settings in persistent app-private storage, not cache.
4. Use Android's Storage Access Framework for files outside Cogdesk storage.
5. Persist user-granted document URI permissions when Android provides them.
6. Check file existence, access rights, available space and storage availability before each operation.
7. Treat cache files as disposable and recreate them when missing.
8. Never assume external storage or an SD card remains mounted.
9. Never access another app's private data or protected Android system paths.

## Application package proposal

A `.cogpkg` package contains a manifest, an Android ARM64 executable or supported module, required assets, and a dependency manifest. The installer validates the package before writing files. Executable modules must be signed and verified. Prefer code compiled into the APK for the first release rather than downloading and executing arbitrary code.

## Development sequence

1. Preserve the existing CogFS crate and add tests for missing files, permissions, removable storage and interrupted installs.
2. Add the egui/eframe graphical shell while retaining Ratatui.
3. Add an app-private asset and package directory service.
4. Add the file manager using CogFS and Android document-provider access.
5. Add the launcher, taskbar, settings and image viewer.
6. Add system metrics limited to Android-supported APIs.
7. Add signed package install, update and rollback.
8. Build and test an ARM64 Android APK on a real device.

## Acceptance checks

- The app starts without Termux.
- Bundled PNG icons load when offline.
- Installed apps find their bundled assets after app restart.
- Missing assets produce a clear recovery message, not a panic.
- File access outside Cogdesk uses user-granted Android access.
- Removing an SD card does not crash the file manager.
- Package installation rejects corrupt or unsigned packages.
- Existing CogFS tests continue to pass.
- Ratatui remains available as a terminal interface.

## Official Android references

- App-specific storage: https://developer.android.com/training/data-storage/app-specific
- Storage Access Framework: https://developer.android.com/guide/topics/providers/document-provider
- Android NDK concepts: https://developer.android.com/ndk/guides/concepts
- Android security guidance: https://developer.android.com/privacy-and-security/security-tips
