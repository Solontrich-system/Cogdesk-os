# Cogdesk OS 1.0 consolidated source

This source combines:
- CogdeskOS v1.0 source archive
- Rustio Termux touch patch
- Rustio theme manager patch

The touch and theme patches are applied over the v1.0 source.
The product-facing UI label is Cogdesk.
The Rustio palette remains the default theme name.
`crates/cogdesk/src/ui/chrome.rs` is intentionally excluded.
The UI module has no `chrome` module declaration or imports.

Build from the project root with:

    cargo test --workspace
    cargo build --release -p cogdesk

Termux setup and launch instructions remain in `ANDROID_TERMUX.md`
and the scripts under `scripts/`.

Build status: source consolidation completed. A Rust compiler was not
available in the file-processing environment, so compilation and tests
were not executed here. Run the commands above in Termux before treating
this archive as a verified release.
