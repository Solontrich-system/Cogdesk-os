#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

fail() {
  printf '\n[Cogdesk] %s\n' "$1" >&2
  exit 1
}

command -v cargo >/dev/null 2>&1 || fail "Cargo is missing. Run: bash scripts/termux-setup.sh"
command -v rustc >/dev/null 2>&1 || fail "rustc is missing. Reinstall the Rust package in Termux."

printf '[Cogdesk] Workspace: %s\n' "$ROOT"
printf '[Cogdesk] rustc: '; rustc --version
printf '[Cogdesk] cargo: '; cargo --version

printf '\n[1/3] Checking workspace and dependencies...\n'
cargo check --workspace || fail "cargo check failed. Copy the FIRST error above; later errors may be cascading."

printf '\n[2/3] Running tests...\n'
cargo test --workspace || fail "cargo test failed. Copy the FIRST failing test/error above."

printf '\n[3/3] Building the Termux executable...\n'
cargo build --release -p cogdesk || fail "Release build failed. Copy the FIRST compiler error above."

printf '\n[Cogdesk] SUCCESS: check, tests, and release build all passed.\n'
printf '[Cogdesk] Launch with: ./scripts/run-termux.sh\n'
