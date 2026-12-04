#!/usr/bin/env sh

#===============================================================================
# Repository/Hooks.sh - Wire the tracked .githooks/ directory into every repo.
#===============================================================================
#
# git never clones hooks and never clones `core.hooksPath` - both live in the
# local .git/config. A fresh clone therefore has the tracked .githooks/ files
# but nothing points at them, so pre-commit, post-checkout and post-merge
# silently do not run.
#
# This script points every repository at its own .githooks/ directory:
#
#   * root repository and every initialised submodule, recursively
#   * only where a .githooks/ directory actually exists, so repositories that
#     rely on .git/hooks keep working
#   * hook files are made executable, because a clone may drop the mode bit
#
# Idempotent and offline - safe to run on every checkout.
#
# Usage:
#   sh Maintain/Repository/Hooks.sh
#===============================================================================

set -e

Current=$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)
Root=$(cd -- "$Current/../.." >/dev/null 2>&1 && pwd)

# shellcheck disable=SC2164
cd "$Root"

echo "[Repository/Hooks] Wiring core.hooksPath for the root repository"

if [ -d .githooks ]; then
	git config core.hooksPath .githooks
	chmod +x .githooks/* 2>/dev/null || :
	echo "[Repository/Hooks] Root: .githooks"
else
	echo "[Repository/Hooks] Root: no .githooks, left alone"
fi

echo "[Repository/Hooks] Wiring core.hooksPath for submodules"

git submodule foreach --recursive --quiet '
	if [ -d .githooks ]; then
		git config core.hooksPath .githooks
		chmod +x .githooks/* 2>/dev/null || :
	fi
	:
' || :

echo "[Repository/Hooks] Verifying"

Wired=$(git config --get core.hooksPath 2>/dev/null || echo "")
if [ "$Wired" != ".githooks" ] && [ -d .githooks ]; then
	echo "[Repository/Hooks] Root hooksPath is '$Wired', expected '.githooks'" >&2
	exit 1
fi

Missing=""
for Hook in pre-commit post-checkout post-merge; do
	if [ -f ".githooks/$Hook" ] && [ ! -x ".githooks/$Hook" ]; then
		Missing="$Missing $Hook"
	fi
done

if [ -n "$Missing" ]; then
	echo "[Repository/Hooks] Not executable:$Missing" >&2
	exit 1
fi

echo "[Repository/Hooks] Done"
