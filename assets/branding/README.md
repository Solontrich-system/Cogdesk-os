# Cogdesk OS branding assets

These are the original supplied 1024×1024 PNG assets. They are included unchanged.

- `app-logo.png` — primary Cogdesk OS logo for README pages, splash/intro screens, documentation and promotional material.
- `app-icon.png` — compact Cogdesk OS icon artwork for future app/package icons, launcher shortcuts and UI branding.

## Integration notes

The current Cogdesk Home application is a Ratatui terminal UI running inside Termux. Ratatui draws terminal cells and does not render PNG files as a native graphical app icon. These files are therefore stored as project assets and are ready for a future Android/GUI shell, website, README or package metadata integration. Their inclusion does not turn the Termux binary into an Android APK or add image rendering to the TUI.

Keep the source PNGs intact. If generating Android adaptive launcher icons later, create separate foreground/background resources from `app-icon.png` and verify safe-area cropping on Android launchers.


The `app-icon.png` asset is referenced by the OS-only System Information screen at `assets/branding/app-icon.png`. The current terminal renderer displays the asset path and project credit; a graphical frontend can draw the PNG.
