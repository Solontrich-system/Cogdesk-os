# Cogdesk Home v0.1 — TUI Preview

## Purpose

Provide Cogdesk with its first visible home screen as an internal Rust process. This is not an Android launcher and is not a standalone Android application.

## Components

- Overview/home panel
- Navigation panel
- CogFS-backed virtual file browser
- Built-in command panel for basic CogFS operations
- Keyboard navigation and help overlay

## Storage boundary

All file operations in the command panel and file browser use the CogFS API. The program does not invoke a host shell and does not browse Android storage. CogFS metadata and payloads are stored under the selected Cogdesk root (default: `.cogdesk` under the current working directory). Set `COGDESK_HOME` to choose another Cogdesk storage root.

## Current command set

`help`, `pwd`, `ls`, `cd`, `mkdir`, `cat`, `write`, `clear`, `home`.

This command set is a temporary internal shell surface. The supplied workspace does not yet contain the separate CogShell crate, so full CogShell integration remains a follow-up milestone.

## Display model

This milestone uses Ratatui/Crossterm to render a full-screen terminal interface. It is suitable for Termux and does not require an Android launcher, APK, VNC server, or X11 server. It is a TUI rather than a native pixel-based GUI; a future graphical backend can preserve the same Cogdesk/CogFS boundary.
