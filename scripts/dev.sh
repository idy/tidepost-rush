#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
mode=${1:-}
if [[ $# -gt 0 ]]; then shift; fi
case "$mode" in
    run|build|test) exec cargo "$mode" --locked "$@" ;;
    package|web|test-web) exec bash "scripts/$mode.sh" "$@" ;;
    *) echo 'Usage: ./scripts/dev.sh {run|build|test|package|web|test-web} [arguments]' >&2; exit 2 ;;
esac
