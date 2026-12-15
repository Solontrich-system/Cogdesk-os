# Cogdesk Home v0.4 — Window Manager

## What changed

Cogdesk now keeps an internal registry of application windows. Home, Files, CogShell, Storage, and Settings can remain open while you switch focus between them. A window strip shows open and minimized windows and highlights the focused one.

## Keyboard controls

| Key | Action |
|---|---|
| `1`–`5` | Open or focus Home, Files, CogShell, Storage, Settings |
| `h`, `f`, `t`, `s`, `g` | Same app shortcuts |
| `Alt+Tab` or `w` | Cycle through visible windows |
| `o` | Open/focus the current app |
| `m` | Minimize focused window |
| `r` | Restore the most recently minimized window |
| `x` | Close focused window |
| `:` | Open/focus CogShell command prompt |
| `?` | Help |
| `q` | Quit Cogdesk |

## Scope

This is a terminal window manager: application windows are represented as managed workspace views and a window strip, not independently movable pixel windows. It runs inside the Termux terminal and does not create an Android launcher, APK, or native Android GUI.

## Validation

The source package was updated and archive-level checks are performed at packaging time. Rust compilation and workspace tests must still be run in Termux because this packaging environment does not provide `cargo` or `rustc`.
