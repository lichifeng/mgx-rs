#!/usr/bin/env bash
# Serve this folder over HTTP (the demo cannot run from file://).
set -euo pipefail
cd "$(dirname "$0")"
echo "Serving $(pwd) at http://localhost:8000/"
exec python3 -m http.server 8000
