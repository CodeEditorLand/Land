#!/usr/bin/env sh
#===============================================================================
# Maintain/Update/Cargo.sh - Cargo-only update pass.
#===============================================================================
#
# Same policy, one ecosystem. `cargo upgrade` runs only under --mode=latest;
# otherwise this is `cargo update` inside the declared ranges.
#
#   cargo upgrade --incompatible --ignore-rust-version   (latest)
#   cargo update                                        (defined)
#   nothing                                             (outdated)
#
# Afterwards the program writes registry-governed pins (Registry.json
# effectiveLatest) and expands unfinished ranges from Cargo.lock. Nothing
# below Dependency/ is written unless --dangerous is passed.
#
# Usage:
#   sh Maintain/Update/Cargo.sh
#   sh Maintain/Update/Cargo.sh --mode=latest
#===============================================================================

set -e

ScriptDir="$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)"

exec node "$ScriptDir/Program/Index.ts" apply --ecosystem=cargo "$@"
