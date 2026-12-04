#!/usr/bin/env sh
#===============================================================================
# Maintain/Update.sh - the one dependency-update entry point for Land.
#===============================================================================
#
# Every decision is in Policy.json (what may change) and
# Maintain/Update/Registry.json (who owns which dependency). This script only
# picks the intent and hands it to Maintain/Update/Program/Index.ts.
#
# Usage:
#   sh Maintain/Update.sh                    # apply, whatever Policy.json says
#   sh Maintain/Update.sh plan               # show the plan, change nothing
#   sh Maintain/Update.sh install            # first install for this mode
#   sh Maintain/Update.sh pin                # write registry-governed pins
#   sh Maintain/Update.sh tools              # report required binaries
#   sh Maintain/Update.sh tools --install    # install what is missing
#   sh Maintain/Update.sh latest             # apply with --mode=latest
#   sh Maintain/Update.sh dangerous          # apply --mode=latest --dangerous
#
# Modes (Policy.json "mode", overridable with --mode=):
#   defined   manifests win: cargo update within declared ranges only
#   outdated  committed tree wins: frozen install, nothing updated
#   latest    registry wins: rewrite every declared version to latest
#
# Dependency/ is never touched unless `dangerous` is passed: the vendored
# fork is ours to patch, not ours to bump.
#
# Requires: node >= 22
#===============================================================================

set -e

ScriptDir="$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)"
LandRoot="$(cd -- "$ScriptDir/.." >/dev/null 2>&1 && pwd)"

Program="$ScriptDir/Update/Program/Index.ts"

if ! command -v node >/dev/null 2>&1; then
	echo "Update: node is required (see requirements/Binaries.json)." >&2
	exit 1
fi

if [ ! -f "$Program" ]; then
	echo "Update: missing $Program" >&2
	exit 1
fi

case "${1:-apply}" in
latest)
	shift
	exec node "$Program" apply --mode=latest "$@"
	;;
dangerous)
	shift
	echo "Update: dangerous - writes may enter Dependency/<Vendor>/Dependency/*." >&2
	exec node "$Program" apply --mode=latest --dangerous "$@"
	;;
scopes | plan | apply | pin | install | tools | verify)
	exec node "$Program" "$@"
	;;
*)
	exec node "$Program" apply "$@"
	;;
esac
