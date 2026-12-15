#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is missing. Run: bash scripts/termux-setup.sh" >&2
  exit 1
fi

if [[ -z "${TERMUX_VERSION:-}" && "${PREFIX:-}" != "/data/data/com.termux/files/usr" ]]; then
  echo "Warning: this does not look like a Termux session. Continuing with the host Rust toolchain."
fi

export COGDESK_HOME="${COGDESK_HOME:-$HOME/.cogdesk}"
mkdir -p "$COGDESK_HOME"
echo "Starting Cogdesk with data in: $COGDESK_HOME"
exec cargo run --release -p cogdesk
