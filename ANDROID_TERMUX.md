# Running Cogdesk on Android with Termux

Cogdesk is an environment/process with its own home screen, not an Android launcher and not an APK. On Android today, the supported preview runtime is Termux: Termux supplies the terminal session and Rust toolchain; Cogdesk draws its full-screen text UI in that terminal and stores its own data under `$HOME/.cogdesk` by default.

This is not yet a native pixel-based Android GUI, a bootable Android replacement, or a background Android service. It does not take over Android's home screen. Android remains the host operating system while Cogdesk runs inside Termux.

## Requirements

- Android device supported by Termux (ARM64/aarch64 is the expected phone target).
- Termux installed from a trusted distribution source.
- A reasonably recent Termux terminal with ANSI/alternate-screen support.
- Network access for the first Cargo dependency download.

## Setup

From the extracted Cogdesk workspace directory in Termux:

```sh
bash scripts/termux-setup.sh
cargo check --workspace
cargo test --workspace
./scripts/run-termux.sh
```

If the shell scripts lose executable permissions after extraction, invoke them with `bash` as shown above. You can also launch directly:

```sh
COGDESK_HOME="$HOME/.cogdesk" cargo run --release -p cogdesk
```

## Android/phone keyboard controls

Number shortcuts are provided because some Android soft keyboards do not expose function keys:

- `1` Home
- `2` Files
- `3` CogShell panel
- `4` Storage
- `5` Settings
- `:` enter a Cogdesk command
- `Esc` return to Home
- `?` help
- `q` quit Cogdesk

The `h`, `f`, `t`, `s`, and `g` shortcuts remain available. In the file browser, Up/Down selects and Enter opens a directory. Backspace navigates to its parent. `n` starts a new file command, `m` a new folder command, `r` pre-fills rename, and `d` pre-fills delete; review the command before pressing Enter. In Settings, `v` and `z` toggle preferences that are saved between launches.

## Data and Android shared storage

Cogdesk's virtual files live in its CogFS data root (`$HOME/.cogdesk` by default), not automatically in Android's shared Downloads directory. To access shared storage from Termux, first grant Termux storage permission with `termux-setup-storage`; then choose an explicit CogFS import/export workflow. Do not point CogFS's internal database/object store directly at shared storage unless that backend is deliberately designed and tested for it.

## Validation status

The source includes a Termux setup and launch script. Android device validation still has to be performed on the target phone. A successful Linux desktop build does not prove Android runtime compatibility. Run `cargo check --workspace` and `cargo test --workspace` on-device and report any errors before treating this milestone as verified.

## One-command validation

After setup, run this before launching:

```sh
bash scripts/verify-termux.sh
```

It runs the workspace check, all tests, and a release build in sequence. It stops at the first failing stage and prints a targeted hint. If it fails, share the **first error**, not the full cascade of follow-up messages.
