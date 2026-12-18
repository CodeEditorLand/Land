#!/usr/bin/env sh
# Bring up the Land Console telemetry stack (collector + Jaeger). Idempotent.
# Internal development/research only: never part of a product build.
set -e
SCRIPT_DIR=$(cd "$(dirname "$0")" && pwd)
ComposeFile="$SCRIPT_DIR/Console.yaml"

if ! command -v docker >/dev/null 2>&1; then
	echo "[Land/Container] WARN: docker not found on PATH - skipping Console telemetry." >&2
	exit 0
fi

docker compose -f "$ComposeFile" up -d

echo ""
echo "Land Console telemetry stack up:"
echo "  Jaeger UI       http://127.0.0.1:16686"
echo "  OTLP HTTP       http://127.0.0.1:4318"
echo "  OTLP gRPC       http://127.0.0.1:4317"
echo "  Live logs       docker compose -f Land/Container/Console.yaml logs -f Collector"
