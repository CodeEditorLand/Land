#!/usr/bin/env sh
# Tear down the Land REPL telemetry stack. The named volume keeps the JSONL.
set -e
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
docker compose -f "$SCRIPT_DIR/REPL.yaml" down
