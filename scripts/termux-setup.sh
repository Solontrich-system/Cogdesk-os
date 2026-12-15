#!/data/data/com.termux/files/usr/bin/bash
set -euo pipefail

if [[ -z "${TERMUX_VERSION:-}" && "${PREFIX:-}" != "/data/data/com.termux/files/usr" ]]; then
  echo "This setup script is intended for Termux on Android." >&2
  exit 1
fi

pkg update -y
pkg install -y rust clang make pkg-config

echo
echo "Cogdesk build tools installed. From the Cogdesk workspace root run:"
echo "  cargo check --workspace"
echo "  cargo test --workspace"
echo "  ./scripts/run-termux.sh"
