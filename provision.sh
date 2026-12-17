#!/bin/bash
set -eu
sudo apt-get update
sudo DEBIAN_FRONTEND=noninteractive apt-get install -y --no-install-recommends gcc libc6-dev openjdk-21-jdk-headless make bubblewrap mount
curl -fsS https://sh.rustup.rs -o /tmp/install-rust
sh /tmp/install-rust -y --default-toolchain stable
source "$HOME/.cargo/env"
CARGO_TARGET_DIR=/tmp/target cargo build --locked
