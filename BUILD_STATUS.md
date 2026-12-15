# Build status — CogFS v0.9

- Source milestone: CogFS v0.9.0
- Added SQLite-backed CogFS user/group identity registry and supplementary group membership.
- Added named-user and named-group ACL entries with group-class mask semantics.
- Added identity and ACL administration APIs, plus ACL inspection/removal.
- Existing owner/group/other permission behavior is preserved when no ACL entries exist.
- Added tests for supplementary group ACLs, mask behavior, named user grants/removal, admin-only identity management and ACL cascade deletion.
- Schema marker advanced to 6 using additive tables; no rewrite of existing entry rows.
- Not compiled or executed: Rust toolchain unavailable in this environment.
- Not validated: Android runtime, full POSIX ACL conformance, hostile multi-process authorization races, integration with CogCore authentication.
- This is an interim CogFS milestone, not the final Cogdesk OS archive.


## Cogdesk Home v0.7 status

- Added file-manager quick actions that prefill CogShell commands for create, folder creation, rename and delete. Changes are only made after the user submits the command.
- Added persistent `show_hidden` and `show_sizes` preferences in `cogdesk.conf` beside the CogFS database.
- Storage dashboard now inventories the full virtual CogFS namespace with a 256-directory cap and explicit partial-scan warning.
- Added tests for preference parsing and persistence across desktop sessions.
- Static checks performed in this environment: Cargo TOML parsing and `bash -n` for all shell scripts. ZIP integrity is checked at packaging time.
- Not verified: `cargo check`, `cargo test`, release build, Android NDK/Termux compatibility, or on-device interaction. This environment does not have `rustc` or `cargo`.

## OS-only System Information update

- The active SystemInfo provider contains only operating system, OS release, kernel version and architecture.
- CPU, memory, battery, network and process diagnostic screens and navigation paths have been removed.
- Rust compilation and Termux runtime validation must be performed on the user's Termux installation.

## OS-only System Information update

- The SystemInfo provider and screen expose only operating system, OS release, kernel version and architecture.
- The screen identifies Cogdesk OS as built by Solontrich.
- The application icon is bundled at `assets/branding/app-icon.png`.
- Static manifest and shell-script checks pass. Rust compilation and Termux runtime validation still need to be run on-device.
