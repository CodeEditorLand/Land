#!/usr/bin/env bash
set -euo pipefail
Dir=$(cd -- "$(dirname -- "$0")" && pwd)
docker compose --env-file "$Dir/Runtime.env" -f "$Dir/Compose.yaml" down
