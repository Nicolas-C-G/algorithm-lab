#!/bin/bash
set -euo pipefail
id=${1:?Supply a dedicated tunnel ID, never an API key}
[[ $id =~ ^tunnel_[[:alnum:]_-]+$ ]] || { echo "Invalid tunnel ID" >&2; exit 2; }
umask 077
tmp=$(mktemp -d)
trap 'unlink "$tmp/algorithm-lab.yaml" 2>/dev/null || true; rmdir "$tmp"' EXIT
cat >"$tmp/algorithm-lab.yaml" <<YAML
config_version: 1
control_plane:
  base_url: "https://api.openai.com"
  tunnel_id: "$id"
  api_key: "env:CONTROL_PLANE_API_KEY"
health:
  listen_addr: "127.0.0.1:8081"
mcp:
  server_urls:
    - channel: main
      url: "http://127.0.0.1:8080/mcp"
YAML
tunnel-client profiles add algorithm-lab --from-file "$tmp/algorithm-lab.yaml"
