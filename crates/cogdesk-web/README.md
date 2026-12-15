# Cogdesk browser preview

This is a Rust and WebAssembly preview of Cogdesk's interface.

It provides interactive sample pages for Home, Files, CogShell, Storage,
Settings, Apps, System, and Themes. File and shell actions use sample data.
They do not connect to the Android app or the real CogFS database.

## Run in GitHub Codespaces

1. Open the repository in Codespaces.
2. Install Rust's WebAssembly target: `rustup target add wasm32-unknown-unknown`.
3. Install Trunk: `cargo install trunk --locked`.
4. Run `cd crates/cogdesk-web && trunk serve --address 0.0.0.0`.
5. Open forwarded port 8080 in the Ports panel.

The preview is built entirely from Rust. Trunk generates the browser loader.
