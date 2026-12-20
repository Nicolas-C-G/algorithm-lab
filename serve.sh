#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
source "$HOME/.cargo/env"
umask 077
export CARGO_TARGET_DIR=/tmp/target
LAB_SETTINGS=$(python3 settings.py "$@")
LAB_RUST=$(rustc --print sysroot)
export LAB_SETTINGS LAB_RUST LAB_DIR=/run/algorithm-lab
export MCP_DATA_ROOT="$LAB_DIR/data"
sudo install -d -m 700 -o "$(id -u)" "$LAB_DIR"
mkdir -p log
exec >>log/app 2>&1
cargo build --locked --offline
exec "$CARGO_TARGET_DIR/debug/algorithm-lab"
