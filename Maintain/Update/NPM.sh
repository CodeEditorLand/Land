#!/usr/bin/env sh
#===============================================================================
# Maintain/Update/NPM.sh - npm-only update pass.
#===============================================================================
#
# `ncu` runs only under --mode=latest. The scope is the npm workspace as
# discovered from Policy.json, which is Land/ and Element/ - the vendored
# Dependency/<Vendor>/NPM/** packages are in pnpm-workspace.yaml but NOT in
# the update scope, because they are forks, not dependencies.
#
# Equivalent to Maintain/Fn/Update/NPM.sh in the Maintain tree, with the
# flags moved into Policy.json:
#
#   ncu -u --dep "prod,dev,optional,peer,bundle" --concurrency 12
#       --target latest --reject <Policy.npm.reject>
#
# Usage:
#   sh Maintain/Update/NPM.sh
#   sh Maintain/Update/NPM.sh --mode=latest
#===============================================================================

set -e

ScriptDir="$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)"

exec node "$ScriptDir/Program/Index.ts" apply --ecosystem=npm "$@"
