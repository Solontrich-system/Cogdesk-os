# CogFS — Cogdesk OS filesystem

CogFS is a metadata-backed virtual filesystem for Cogdesk OS. Its virtual namespace and metadata live in SQLite; payload files are stored as opaque objects through a pluggable `StorageBackend`.

## Current milestone: v0.8

- Virtual mount points with named policy roots (not privileged OS/device mounts).
- Read-only mount policies and cross-mount boundary checks.
- Per-mount payload byte quotas, including ancestor quota enforcement for nested mounts.
- Seekable read handles and streaming transfer APIs from v0.7.
- Owner/group/other permissions, journaled object replacement, recovery, and a single active writer mount.

## Architecture reference

CogFS continues to use [rust-vfs](https://github.com/manuel-woelker/rust-vfs) as its primary VFS architecture reference. `open-vfs` and `cap-std` are comparative references for mount tables/quotas and capability-oriented host path confinement respectively; they are not runtime dependencies in this milestone.

## Build and validation

Workspace crate: `crates/cogfs`. Run `cargo test --workspace` with a Rust toolchain to validate. This package has not been compiled or tested in the current build environment. Android/Termux target validation remains outstanding.

See `COGFS_V0.8_DESIGN.md` and `BUILD_STATUS.md` for scope and limitations.


## v0.9 identity and ACL APIs

CogFS now supports internal users/groups (`create_user`, `create_group`, `add_user_to_group`), supplementary groups on `Credentials::with_groups`, and named-user/named-group ACLs (`set_acl`, `get_acl`, `remove_acl`, `clear_acl`). These identities are virtual CogFS principals, not Android accounts. See `COGFS_V0.9_DESIGN.md` for evaluation and portability details.


## Cogdesk Home Screen (early TUI preview)

The workspace now includes `crates/cogdesk`, a Rust terminal user interface that acts as Cogdesk's own first home screen. It is not an Android launcher, Android application, or a replacement launcher. It runs as a Cogdesk process and uses CogFS for its virtual files and directories.

Run it from the workspace root with:

```sh
cargo run -p cogdesk
```

The first preview contains an Overview screen, a CogFS file browser, and a small built-in CogShell-style command panel. The command panel currently implements `help`, `pwd`, `ls`, `cd`, `mkdir`, `cat`, `write`, `clear`, and `home`. It never invokes the Android/Linux host shell. The full CogShell crate is not yet present in this source package, so this is an initial internal command interface rather than the completed CogShell integration.

Keyboard: `h` home, `f` files, `t` shell output, `:` enter a command, `?` help, `q` quit. In Files, use arrows and Enter to navigate directories, Backspace to go up.

**Display note:** this is a full-screen terminal UI (TUI), not a pixel-based Android GUI. It gives Cogdesk a visible, interactive home screen directly in Termux without adding an Android launcher or app. A native graphical renderer would require a display backend; that can be considered later without changing CogFS.

## Cogdesk Home v0.2 — workspace tools

The next home-screen milestone adds dedicated Storage and Settings pages, command history (Up/Down while entering a command), and additional internal CogFS commands:

- `touch <file>` creates an empty virtual file.
- `rm <file>` removes a virtual file.
- `rmdir <dir>` removes an empty virtual directory.
- `mv <source> <destination>` renames/moves within CogFS boundaries.
- `stat <path>` displays CogFS metadata and mode bits.
- `mounts` lists virtual CogFS mounts.
- `check` runs the CogFS integrity scan.

Navigation: `h` Home, `f` Files, `t` CogShell, `s` Storage, `g` Settings, `Tab` cycles pages, `:` opens the command prompt, `?` opens help, and `q` exits. Settings includes a compact sidebar-width toggle (`m`).

These commands call CogFS APIs directly. They do not execute Termux, Android, or host operating-system shell commands. The command interface is still the built-in Cogdesk shell preview; it is not yet a separate full CogShell crate. This remains a terminal-rendered desktop (TUI), not a native pixel-based graphical display.


## Cogdesk Home v0.4 — Window manager

Cogdesk now tracks open application windows for Home, Files, CogShell, Storage, and Settings. The window strip shows open/minimized state; use `Alt+Tab` or `w` to switch focus, `m` to minimize, `r` to restore, and `x` to close. Keys `1`–`5` (or `h/f/t/s/g`) open or focus each app. This is a terminal window manager with managed workspace views, not a floating pixel-window GUI. See `COGDESK_HOME_V0.4.md`.

## Cogdesk Home v0.5 — phone-first workspace

The main interface is now designed around a narrow portrait phone terminal: one app view fills the screen, with compact app navigation at the bottom. The desktop sidebar, window strip, and window/minimize model have been removed. Use `1`–`5` or the bottom navigation labels to switch apps, `Tab` / `Shift+Tab` to move between apps, and `:` for the CogShell command prompt. App/session state and CogFS data remain available when switching views.

This is still a keyboard-driven Ratatui TUI inside Termux, not a touch-enabled native Android interface. See `COGDESK_HOME_V0.5.md` for the exact scope and limitations.

## Source layout (cogdesk)

`src/main.rs` runs the boot sequence, then the UI. `boot.rs` mounts CogFS, `tui.rs` owns the terminal,
`input.rs` handles keys, `shell.rs` holds CogShell commands, `desktop.rs` holds session state,
`paths.rs` resolves virtual paths and `ui/` draws the screens.


## Cogdesk Home v0.6 — workspace apps and dashboard

The next-stage prototype adds a dedicated Applications launcher (press `6` or `a`), keyboard selection and launch, and `apps` / `open <app>` CogShell commands. The file browser now sorts directories first and supports a hidden-file visibility preference (`v` on Settings); file previews are available with `p` from Files. Settings exposes session preferences for hidden-file visibility and file-size display. The Storage page reports a bounded recursive inventory of the current virtual directory subtree (files, directories and logical payload bytes), alongside mount and integrity information.

File operations remain CogFS-backed: use CogShell commands such as `mkdir`, `touch`, `write`, `mv`, `rm`, `rmdir`, `cat`, `stat` and `ls`. The storage figure is a logical CogFS payload count, not Android free disk space. The recursive scan is capped at 256 directories to keep the phone UI responsive. Settings are session preferences and are not yet persisted across restarts.


## Cogdesk Home v0.7 — next-stage usability

- **File manager:** directory-first listing, hidden-file toggle, size display, file preview, and quick actions. In Files, select an item then press `r` to prefill a rename command or `d` to prefill a delete command. Press `n` for a new file and `m` for a new folder. Review the command and press Enter to execute it; Esc cancels.
- **Application launcher:** press `6` or `a`, use Up/Down, then Enter to launch Home, Files, CogShell, Storage, or Settings. CogShell also supports `apps` and `open <app>`.
- **System settings:** `v` toggles hidden files and `z` toggles file sizes. These preferences persist in `cogdesk.conf` beside the CogFS database. This file stores Cogdesk preferences only; it does not change Android settings.
- **Storage dashboard:** reports a bounded inventory of the entire virtual CogFS namespace, mount policies, and integrity scan. It explicitly reports when the 256-directory scan cap is reached. Payload bytes are logical CogFS file sizes, not Android device free space.
- **CogShell:** continues to use CogFS APIs only; it never forwards commands to the Termux host shell.

File quick actions prefill a CogShell command rather than immediately modifying data, so the user can inspect or cancel it before submission. The current shell parser is intentionally simple; avoid spaces in filenames when using the quick rename/delete shortcuts.

## Cogdesk OS branding assets

The supplied project logo and application icon are included unchanged in `assets/branding/`:

- `assets/branding/app-logo.png` — primary project logo for documentation, splash/intro material and promotional use.
- `assets/branding/app-icon.png` — application icon artwork reserved for future Android/package and graphical launcher integration.

Both are 1024×1024 PNGs. The current app is a terminal UI inside Termux, so it does not display PNG artwork as a native launcher icon. These assets are packaged and ready for a future graphical shell or Android wrapper; no APK or native image-rendering feature is implied. See `assets/branding/README.md`.


## System Information

Press `7` or `i` to open the OS-only System Information screen. It shows operating system, OS release, kernel version and architecture, and identifies the project as **Cogdesk OS — Built by Solontrich**. The former CPU, memory, battery, network and process diagnostic screens have been removed. See [SYSTEM_INFORMATION.md](SYSTEM_INFORMATION.md).

## Rustio Theme Manager

The default Cogdesk appearance is **Rustio**, based on Cogdesk OS – Rust Theme v3
(graphite/charcoal surfaces with copper-orange accents and warm amber highlights).
The built-in Theme Manager is available with `8` or from the Applications launcher.
Use Up/Down to select a palette and Enter to apply it. The selected theme is saved
as `theme=<name>` in `cogdesk.conf` beside the CogFS database.

Built-in palettes: Rustio (default), Midnight, Forest and Violet. Theme rendering,
selection and persistence are part of the existing Ratatui UI; no new runtime
dependencies or Android permissions are required. The title bar, navigation,
dialogs, screens and theme preview all use the active palette. The existing
`ui/chrome.rs` is not included. The updated UI renders its own navigation.
