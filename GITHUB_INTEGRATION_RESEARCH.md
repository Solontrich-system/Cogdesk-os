# GitHub integration research — Cogdesk Home v0.7

Research checked on 2026-12-13. These are candidate references, not dependencies already added to Cogdesk.

## Recommended approach

Keep Cogdesk's existing Ratatui/Crossterm UI and CogFS API as the integration boundary. Avoid importing a complete desktop application into this small phone-first TUI. Add dependencies one at a time, behind tests, and run `cargo check --workspace` on the actual Termux installation after each change.

## Candidate projects

### 1. Ratatui — primary UI foundation

- Repository: https://github.com/ratatui/ratatui
- License: MIT
- GitHub release observed: `ratatui-v0.30.2`.
- Use: layouts, widgets, stateful lists, panels, theming and terminal rendering.
- Cogdesk currently uses `ratatui = "0.29"`. Do not upgrade blindly; 0.30 may contain breaking changes. Upgrade in a separate branch and run all UI rendering tests.

### 2. tui-file-explorer — possible future file-manager widget

- Repository: https://github.com/sorinirimies/tui-file-explorer
- License: MIT OR Apache-2.0.
- The current main-branch manifest reports version `4.0.12`, Rust `1.90`, edition `2024`, Ratatui `0.30`, and Crossterm `0.29`.
- Provides embeddable `FileExplorer` / `DualPane` widgets and optional preview, persistence and full-app features.
- Assessment: promising API for a later file-manager upgrade, but **not a drop-in dependency** for this workspace (currently edition 2021, Ratatui 0.29, Crossterm 0.28). First confirm Termux Rust is at least 1.90, then upgrade Ratatui/Crossterm together and test Android. Keep CogFS as the backing filesystem; do not let the widget write directly to Cogdesk's host database/object paths.

### 3. tuiui — desktop interaction reference, not a dependency

- Repository: https://github.com/jaylfc/tuiui
- License: MIT.
- Current manifest reports version `0.2.17`, Rust `1.95`, edition `2021`, Crossterm `0.29`, and dependencies including `portable-pty`, `alacritty_terminal`, `sysinfo`, and `toml`.
- It demonstrates terminal windows, a dock, launcher, settings and a file manager.
- Assessment: useful design reference for future windowing and app lifecycle. It is a complete terminal desktop and has a higher toolchain requirement; do not merge its whole architecture into Cogdesk's simpler phone-first screen.

### 4. sysinfo — future system dashboard data

- Repository: https://github.com/GuillaumeGomez/sysinfo
- License: MIT.
- Current main-branch manifest reports version `0.40.5`, Rust `1.95`, edition `2024`.
- Use: CPU, memory, process, disk and network metrics where supported.
- Assessment: useful for a later *host system* dashboard, but the current Rust MSRV is high and Android/Termux behavior must be verified. Cogdesk's existing storage page intentionally reports CogFS logical payload sizes, not Android free space. Keep those metrics separate and clearly labelled.

### 5. FileManagerTUI — feature reference only

- Repository: https://github.com/NguyenSiTrung/FileManagerTUI
- License: MIT.
- Rust/Ratatui terminal file manager with dual panes, previews, fuzzy search, operations and embedded terminal.
- Assessment: feature inspiration, but repository metadata observed a small community and an October 2026 last push. Prefer the more clearly embeddable `tui-file-explorer` if its newer Rust/Ratatui requirements become acceptable.

## Integration order

1. Stabilize CogFS and keep every file operation behind CogFS APIs.
2. Improve the existing file manager with safe create/rename/delete workflows.
3. Add persistent settings and a bounded storage inventory (implemented in this v0.7 source stage).
4. Confirm the Rust/Cargo versions installed in Termux.
5. If Rust 1.90+ is available, evaluate Ratatui 0.30 + Crossterm 0.29 and then prototype `tui-file-explorer` in a separate branch.
6. Only after the Android build passes, evaluate optional `sysinfo` support for host CPU/RAM/disk data.

Do not add all these crates at once. The current Termux build has not yet been validated in this environment; keeping dependency churn low is the safest way to avoid another cascade of compiler errors.
