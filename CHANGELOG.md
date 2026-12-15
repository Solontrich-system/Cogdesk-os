# Changelog

## Cogdesk Home v0.3 — Android/Termux readiness
- Added Termux setup and launch scripts.
- Added Android/Termux platform label and `about` command.
- Added number-key navigation for Android soft keyboards and Escape-to-Home.
- Added Android runtime, data-root, shared-storage, and validation documentation.

## Cogdesk Home v0.2 — Workspace tools
- Added Storage and Settings pages, command history, and additional CogFS commands.

## Cogdesk Home v0.1 — First TUI preview
- Added Overview, CogFS file browser, and internal command interface.

## Cogdesk Home v0.4 — Window Manager

- Added an internal application window registry for Home, Files, CogShell, Storage, and Settings.
- Added a visible window strip with focused/minimized state.
- Added open/focus, Alt+Tab switching, minimize, restore, and close controls.
- App shortcuts now open or focus windows rather than merely changing a page.
- Closing or minimizing every window leaves the desktop available for restoring or opening apps.

## Cogdesk Home v0.5

- Reoriented the interface around a portrait phone terminal.
- Replaced the desktop sidebar/window-strip layout with compact bottom app navigation.
- Removed the internal desktop window/minimize/focus model.
- Added next/previous app navigation and documented the TUI's keyboard-only limitation.

## Review hardening — 2026-12-13

- Added `scripts/verify-termux.sh` to run workspace checking, all tests, and the release build in one repeatable sequence.
- Documented the one-command Termux validation workflow and how to report the first actionable error.

## Prototype hardening follow-up

- Fixed CogShell `touch` so it does not truncate an existing file.
- Made command/argument separation accept tabs and repeated whitespace.
- Added regression tests for the `touch` data-loss case and whitespace parsing.
- Added `scripts/verify-termux.sh` as the single sequential pre-prototype validation command.

Rust compilation and tests still require execution in Termux; this packaging environment has no Cargo or rustc.


## Cogdesk Home v0.7 — usability and persistence

- File manager shortcuts for creating files/folders, renaming, and deleting the selected item by opening a prefilled CogShell command. The command is not executed until the user reviews and submits it.
- Settings for hidden-file visibility and file-size display are saved to `cogdesk.conf` beside the CogFS database and restored on the next launch.
- Storage dashboard scans the full virtual CogFS namespace (bounded to 256 directories) and clearly labels totals as logical CogFS payload, not Android free space.
- Added preference parsing and restart-persistence tests.
- Android/Termux compilation and runtime validation still require a real Termux environment.


## Cogdesk OS System Information scope update

- Replaced the active SystemInfo provider with an OS-only data model: operating system, OS release, kernel version and architecture.
- Updated the System Information screen to show only those fields plus the Cogdesk OS / Solontrich credit.
- Removed Device Monitor, Battery Centre, Network Centre and Process Manager screens, navigation entries, launcher entries and diagnostic collectors.
- Bundled `assets/branding/app-icon.png` as the System Information branding asset.

## Cogdesk OS System Information

- System Information displays only operating system, OS release, kernel version and architecture.
- Branding identifies the project as Cogdesk OS, built by Solontrich.
- The application icon is bundled at `assets/branding/app-icon.png`.
- The app launcher and navigation contain seven workspace screens, including System Information.

## Rustio Theme Manager

- Made Rustio (Cogdesk OS – Rust Theme v3) the default appearance.
- Added four selectable palettes: Rustio, Midnight, Forest and Violet.
- Added the Theme Manager as app 8, with a selectable preview and persistent theme choice in `cogdesk.conf`.
- Applied the active palette across the title bar, navigation, screens, dialogs and launcher.
- Kept theme management inside the existing Ratatui UI without adding dependencies; `ui/chrome.rs` is excluded. The updated UI renders its own navigation.
