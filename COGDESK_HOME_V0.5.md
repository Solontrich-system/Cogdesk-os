# Cogdesk Home v0.5 — Phone-first workspace

## Design direction

Cogdesk is intended to run on a phone screen. The home interface is therefore a portrait-first, single-app workspace rather than a desktop layout scaled down to mobile. The app view fills the available terminal area, with a compact navigation bar at the bottom.

## Changes

- Removed the desktop sidebar and window strip from the primary interface.
- Removed the internal window/minimize/focus model from the runtime.
- Home, Files, CogShell, Storage, and Settings are switched as single app views.
- Added a compact bottom app navigation row with numbered destinations.
- Header identifies the current app and uses less horizontal space.
- Layout adjusts its header and navigation height for short terminal screens.
- Shared CogFS, current directory, file selection, command history, and shell output remain in the running session when switching apps.
- Help and Settings describe the phone-first navigation model.

## Controls

| Key | Action |
|---|---|
| `1`–`5` | Home, Files, CogShell, Storage, Settings |
| `Tab` | Next app |
| `Shift+Tab` | Previous app |
| `h`, `f`, `t`, `s`, `g` | App shortcuts |
| `:` | Open CogShell command prompt |
| `↑` / `↓` | Move through files or command history |
| `Enter` | Open selected directory |
| `Backspace` | Parent directory in Files |
| `?` | Help |
| `q` | Quit Cogdesk |

## Important display limitation

This milestone remains a terminal UI (TUI) rendered by Ratatui inside Termux. The bottom navigation is keyboard-selectable; it is not yet a touch target. A true touch-first interface requires a graphical frontend and input backend in a later milestone. The current goal is to make the Termux preview fit a portrait phone terminal cleanly.

## Validation

The source archive is checked for ZIP integrity. This packaging environment does not have `cargo`, `rustc`, or `rustfmt`, so compilation and Rust tests must be run in Termux:

```sh
cargo check --workspace
cargo test --workspace
```
