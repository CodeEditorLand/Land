#!/usr/bin/env sh
#===============================================================================
# Maintain/Update/Python.sh - Python-only update pass.
#===============================================================================
#
# requirements.txt pins ruff and nothing else; there is no Python dependency
# graph to resolve yet, so this reports rather than rewrites unless
# Policy.json sets python.manager to "uv".
#
# Usage:
#   sh Maintain/Update/Python.sh
#===============================================================================

set -e

ScriptDir="$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)"

exec node "$ScriptDir/Program/Index.ts" apply --ecosystem=python "$@"
