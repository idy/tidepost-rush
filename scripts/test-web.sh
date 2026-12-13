#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exec "${PYTHON:-$(command -v python3.12 || echo python3)}" scripts/build.py test-web "$@"
