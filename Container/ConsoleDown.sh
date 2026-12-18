#!/usr/bin/env sh
# Tear down the Land Console telemetry stack. The named volume keeps the JSONL.
set -e
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
docker compose -f "$SCRIPT_DIR/Console.yaml" down
