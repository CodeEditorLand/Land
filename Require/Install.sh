#!/usr/bin/env sh
#===============================================================================
# Require/Install.sh - install the tooling the update pass needs.
#===============================================================================
#
# Reads Binaries.json and Packages.json, probes every entry, and installs only
# what is missing, at the pinned version. Safe to re-run: a present tool is
# left alone.
#
# Usage:
#   sh Require/Install.sh          # report, install nothing
#   sh Require/Install.sh --install
#===============================================================================

set -e

ScriptDir="$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)"
Program="$ScriptDir/../Maintain/Update/Program/Index.ts"

if ! command -v node >/dev/null 2>&1; then
	echo "Require: node is required before anything else." >&2
	echo "  macOS:  brew install node" >&2
	echo "  Linux:  sudo apt install -y nodejs" >&2
	exit 1
fi

exec node "$Program" tools "$@"
