# Cogdesk Home v0.2 — Workspace Tools

## Goal

Extend Cogdesk's own full-screen home environment without introducing an Android launcher or standalone Android application.

## Included

- Overview, Files, CogShell, Storage, and Settings pages.
- Keyboard navigation between all five pages.
- CogFS-backed file listing and directory navigation.
- Internal command history navigated with Up/Down in the command prompt.
- `touch`, `rm`, `rmdir`, `mv`, `stat`, `mounts`, and `check` commands, alongside the initial `help`, `pwd`, `ls`, `cd`, `mkdir`, `cat`, `write`, `clear`, and `home` commands.
- Storage page reports virtual mounts and CogFS integrity scan findings.
- Settings page toggles a compact sidebar width.

## Boundaries

- The command interface calls CogFS directly; it does not spawn a host shell.
- The storage page reports CogFS's virtual mounts, not privileged Android/Linux device mounts.
- `rmdir` removes an empty directory only; recursive deletion is intentionally not exposed by this desktop command.
- The command layer remains an initial integrated Cogdesk shell implementation, not a separate mature CogShell crate.
- The UI is a terminal user interface. It provides Cogdesk with its own visible workspace in Termux, but it is not a pixel-based native GUI.

## Validation status

The source archive was assembled from the uploaded Cogdesk Home v0.1 workspace and updated for this milestone. No Rust toolchain is available in the packaging environment, so this milestone has not been compiled or tested here. Validate on-device with `cargo check --workspace` and `cargo test --workspace` before relying on it.
