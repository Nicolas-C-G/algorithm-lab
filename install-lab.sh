#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
sbx create --name algorithm-lab --skills off --static-mcp none -p 127.0.0.1:8080:8080 shell .
for host in deb.debian.org dhi.io sh.rustup.rs static.rust-lang.org index.crates.io static.crates.io; do
    sbx policy allow network --sandbox algorithm-lab "$host"
done
sbx exec -w "$PWD" algorithm-lab ./provision.sh
