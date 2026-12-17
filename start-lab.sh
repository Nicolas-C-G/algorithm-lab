#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
sbx run --detach --name algorithm-lab
exec sbx exec -w "$PWD" algorithm-lab ./serve.sh "$@"
