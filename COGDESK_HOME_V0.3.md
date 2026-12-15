# Cogdesk Home v0.3 — Android/Termux readiness

This milestone focuses on running Cogdesk as its own environment process on Android through Termux. It does not create an Android launcher, APK, or replacement Android home screen.

## Changes

- Added `scripts/termux-setup.sh` to install the Termux Rust build prerequisites.
- Added `scripts/run-termux.sh` to launch Cogdesk with a persistent `$HOME/.cogdesk` data root.
- Added platform identification to the Home and Settings views and an internal `about` command.
- Added number-key navigation (`1`–`5`) for Android soft keyboards, while retaining letter shortcuts.
- Added `Esc` as a return-to-Home shortcut.
- Added Android/Termux setup, storage-boundary, keyboard, and validation documentation.

## Runtime model

Android remains the host OS. Termux provides the terminal and Rust runtime. Cogdesk draws its own full-screen TUI and operates on CogFS virtual paths. This milestone is not a native Android graphical renderer or a bootable OS.

## Validation

Not compiled or tested in this packaging environment. Run workspace check and tests in Termux on the target Android device.
