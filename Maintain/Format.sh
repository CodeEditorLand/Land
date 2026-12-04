#!/usr/bin/env sh

#===============================================================================
# Format.sh - Format shell, Prettier, Python, Rust and Markdown source code.
#===============================================================================
#
# Usage:
#   sh Maintain/Format.sh               # Run all formatters
#   sh Maintain/Format.sh dos2unix      # Normalize line endings only
#   sh Maintain/Format.sh shell         # Format shell scripts only
#   sh Maintain/Format.sh prettier      # Format TS/JS/JSON/MD only
#   sh Maintain/Format.sh glob          # Format every editor-glob file only
#   sh Maintain/Format.sh python        # Format Python only
#   sh Maintain/Format.sh rust          # Format Rust only
#   sh Maintain/Format.sh markdown      # Format Markdown HTML tables only
#
# Configuration:
#   .editorconfig       - Shared indent/newline rules (shfmt reads this)
#   prettier.config.mjs - Prettier options and plugins (80 cols, tabs)
#   .prettierignore     - Paths excluded from Prettier formatting
#   pyproject.toml      - ruff options (80 cols, tabs)
#   rustfmt.toml        - rustfmt options (nightly, edition 2024, 80 cols)
#                         includes `ignore = [...]` for per-path exclusions
#
#===============================================================================

\set -e

Current=$(cd -- "$(dirname -- "$0")" >/dev/null 2>&1 && pwd)

Root="$Current/.."

#===============================================================================
# Tree Walk
#===============================================================================
#
# Every pass below walks the tree. `find . -not -path ...` only filters what
# find prints: it still descends into Dependency/, node_modules/, Target/ and
# the rest, then discards the entries. Measured on this tree, that is ~588k
# entries visited per pass against ~86k that matter, and the same walk runs
# five times.
#
# `-prune` stops the descent at the directory itself, which is where the time
# goes. Names are matched at any depth. The path-specific entries at the end
# cover directories whose bare name is too generic to prune everywhere.
#
# Dependency/ is not pruned wholesale: `Dependency/<Vendor>/README.md` and
# `Dependency/<Vendor>/Dependency/README.md` are wrapper files this repo owns
# and does format. Only the fork subtree below the second Dependency segment
# is vendored. `Prune all` prunes the whole tree, which is what the Rust pass
# needs to match rustfmt.toml's `ignore = ["Dependency/"]`.
#
# shellcheck disable=SC2046
Prune() {
	if [ "$1" = "all" ]; then
		\printf '%s\n' -name Dependency -o
	fi

	\printf '%s\n' \
		-type d -path '*/Dependency/*/Dependency/?*' -o \
		-name node_modules -o \
		-name .git -o \
		-name Target -o \
		-name target -o \
		-name Archive -o \
		-name dist -o \
		-name bin -o \
		-name Generated -o \
		-name .generated -o \
		-name gen -o \
		-name .turbo -o \
		-name .astro -o \
		-name .next -o \
		-name .swc -o \
		-name .parcel-cache -o \
		-name .eslintcache -o \
		-name .cache -o \
		-name .fingerprint -o \
		-name incremental -o \
		-name deps -o \
		-name NODE -o \
		-path '*/Documentation/Rust/doc' -o \
		-path '*/Documentation/Rust/debug' -o \
		-path '*/Documentation/Rust/release' -o \
		-path '*/tauri-codegen-assets'
}

# Cores to use for the batched passes. xargs needs a positive integer.
Parallel=$( (\command -v nproc >/dev/null 2>&1 && \nproc) ||
	\sysctl -n hw.ncpu 2>/dev/null || \echo 4)

#===============================================================================
# Format Functions
#===============================================================================

FormatLineEndings() {
	\echo "========================================"
	\echo "Format Line Endings"
	\echo "========================================"
	\echo "Tooling: dos2unix"
	\echo "========================================"
	\echo ""

	if ! \command -v dos2unix >/dev/null 2>&1; then
		\echo "Error: dos2unix is not installed."
		\echo "  macOS:  brew install dos2unix"
		\echo "  Linux:  apt install dos2unix  /  dnf install dos2unix"
		\exit 1
	fi

	\cd "$Root"

	# Convert CRLF -> LF on every text file. dos2unix skips binary files
	# automatically. Exclude vendored, build output, and generated paths.
	#
	# shellcheck disable=SC2046
	\find . \( $(Prune) \) -prune -o -type f -print0 |
		\xargs -0 -n 200 -P "$Parallel" \dos2unix -q

	\echo ""
	\echo "Line ending conversion complete."
	\echo ""
}

FormatShell() {
	\echo "========================================"
	\echo "Format Shell"
	\echo "========================================"
	\echo "Tooling: shfmt"
	\echo "Config:  .editorconfig (tabs, indent=4)"
	\echo "========================================"
	\echo ""

	if ! \command -v shfmt >/dev/null 2>&1; then
		\echo "Error: shfmt is not installed."
		\echo "  macOS:  brew install shfmt"
		\echo "  Linux:  apt install shfmt  /  go install mvdan.cc/sh/v3/cmd/shfmt@latest"
		\echo "  https://github.com/mvdan/sh"
		\exit 1
	fi

	\cd "$Root"

	# shfmt reads .editorconfig for indent style/size automatically.
	# Exclude vendored, build output, generated, and Tauri-specific paths.
	#
	# shellcheck disable=SC2046
	\find . \( $(Prune) \) -prune -o -type f -name "*.sh" -print0 |
		\xargs -0 -n 50 -P "$Parallel" \shfmt -w

	\echo ""
	\echo "Shell formatting complete."
	\echo ""
}

FormatPrettier() {
	\echo "========================================"
	\echo "Format Prettier"
	\echo "========================================"
	\echo "Tooling: Format/TypeScript.py  (blank lines, first)"
	\echo "         Prettier              (TS/JS/JSON/MD, second)"
	\echo "Config:  prettier.config.js"
	\echo "Ignore:  .prettierignore"
	\echo "========================================"
	\echo ""

	\cd "$Root"

	# Pass 1: blank-line formatter - inserts blank lines after statement and
	# block boundaries. Runs first so that Prettier can normalize the result.
	\python3 "$Current/Format/TypeScript.py" --All

	# Pass 2: Prettier - formats TS/JS/JSX/TSX/JSON/MD/CSS and everything
	# else covered by prettier.config.js. || \true prevents file-level errors
	# (e.g. plugin issues) from aborting the pipeline.
	# The .bin shim is a symlink whose target is not always executable, so it
	# is tried first and the real entry point is used when the shim is dead.
	# Without the fallback the whole TS/JS/JSON/MD pass silently skips.
	if [ -x "$Root/node_modules/.bin/prettier" ]; then
		"$Root/node_modules/.bin/prettier" --write . \
			--ignore-path ".prettierignore" || true
	elif [ -f "$Root/node_modules/prettier/bin/prettier.cjs" ]; then
		node "$Root/node_modules/prettier/bin/prettier.cjs" --write . \
			--ignore-path ".prettierignore" || true
	else
		\echo "Prettier not found in node_modules - skipping."
		\echo "Run: pnpm install"
	fi

	\echo ""
	\echo "Prettier formatting complete."
	\echo ""
}

FormatMarkdown() {
	\echo "========================================"
	\echo "Format Markdown"
	\echo "========================================"
	\echo "Tooling: Maintain/Format/Markdown.py"
	\echo "========================================"
	\echo ""

	\cd "$Root"

	\python3 "$Current/Format/Markdown.py" --All

	\echo ""
	\echo "Markdown formatting complete."
	\echo ""
}

FormatRust() {
	\echo "========================================"
	\echo "Format Rust"
	\echo "========================================"
	\echo "Tooling: Format/Rust.py      (blank lines, first)"
	\echo "         cargo +nightly fmt  (module tree, second)"
	\echo "         rustfmt direct pass (orphan files, third)"
	\echo "Config:  rustfmt.toml (incl. ignore = [...])"
	\echo "========================================"
	\echo ""

	\cd "$Root"

	# Pass 1: blank-line formatter - inserts blank lines after statement and
	# block boundaries. Runs first so that rustfmt can normalize the result:
	# blank_lines_upper_bound = 1 in rustfmt.toml caps any excess to one line.
	\python3 "$Current/Format/Rust.py" --All

	# Pass 2: cargo fmt - formats every .rs file reachable via `mod`
	# declarations from a crate root. Respects the rustfmt.toml `ignore`
	# list automatically. nightly is pinned by rust-toolchain.toml.
	#
	# A failure here must not abort the script: pass 3 still has to run for
	# orphan files, and Rust.py has already rewritten the tree by this point.
	#
	# rustfmt clamps an explicit width key to max_width and says so once per
	# crate, even when the key already equals it. The widths in rustfmt.toml
	# are at the ceiling by design, so that notice is noise: capture stderr,
	# drop only that phrase, and still surface any other failure verbatim.
	RustLog="${TMPDIR:-/tmp}/land-rustfmt.log"
	\cargo +nightly fmt 2>"$RustLog" ||
		\echo "Warning: cargo +nightly fmt failed - continuing to the orphan pass."
	\grep -v 'cannot have a value that exceeds' "$RustLog" >&2 || :

	# Pass 3: direct rustfmt - catches any .rs files that are NOT part of
	# any crate's module graph (orphan files, planned modules not yet wired
	# into a crate root). Exclusion list mirrors rustfmt.toml `ignore`.
	#
	# Resolve the nightly binary once. Calling `rustup run nightly rustfmt`
	# per file pays the rustup proxy spawn on top of the rustfmt spawn.
	Rustfmt=$(rustup which --toolchain nightly rustfmt 2>/dev/null ||
		\echo "rustfmt")

	# shellcheck disable=SC2046
	\find . \( $(Prune all) \) -prune -o -type f -name "*.rs" -print0 |
		\xargs -0 -n 25 -P "$Parallel" "$Rustfmt" \
			--config-path rustfmt.toml 2>/dev/null || :

	\echo ""
	\echo "Rust formatting complete."
	\echo ""
}

FormatPython() {
	\echo "========================================"
	\echo "Format Python"
	\echo "========================================"
	\echo "Tooling: ruff format"
	\echo "Config:  pyproject.toml ([tool.ruff], 80 columns)"
	\echo "========================================"
	\echo ""

	# Resolve ruff from PATH, then from the uv/pipx tool directory: a tool
	# installed with `uv tool install ruff` lives in ~/.local/bin, which is
	# not on PATH for every shell that runs this script.
	Ruff=$(\command -v ruff 2>/dev/null || \echo "$HOME/.local/bin/ruff")

	if [ ! -x "$Ruff" ]; then
		\echo "Warning: ruff is not installed - skipping Python formatting."
		\echo "  macOS:  brew install ruff"
		\echo "  Linux:  uv tool install ruff  /  pipx install ruff"
		\echo "  https://docs.astral.sh/ruff/"
		\echo ""
		# Not fatal: the combined run must still reach Rust and Markdown.
		\return 0
	fi

	\cd "$Root"

	# ruff reads pyproject.toml, whose extend-exclude covers Dependency,
	# Target, node_modules and the generated trees.
	"$Ruff" format . || true
	"$Ruff" check --fix . || true

	\echo ""
	\echo "Python formatting complete."
	\echo ""
}

FormatGlob() {
	\echo "========================================"
	\echo "Format Files From Glob"
	\echo "========================================"
	\echo "Tooling: Prettier"
	\echo "Ignore:  .prettierignore"
	\echo "========================================"
	\echo ""
	\echo "Same output as 'prettier --write .', but driven by an explicit"
	\echo "glob so it can be pointed at a subset or run from an editor"
	\echo "task. Excludes come from .prettierignore: node_modules, the"
	\echo "vendored forks under Dependency/*/Dependency/, Target,"
	\echo "generated trees and the rustdoc output."
	\echo ""

	\cd "$Root"

	# Same shim-then-entry-point fallback as FormatPrettier: the .bin symlink's
	# target is not always executable, and a dead shim would skip the pass.
	if [ -x "$Root/node_modules/.bin/prettier" ]; then
		"$Root/node_modules/.bin/prettier" \
			--write \
			"**/*.{ts,tsx,mts,cts,js,mjs,cjs,jsx,json,jsonc,md,mdx,astro,svelte,toml,yml,yaml,css,scss,html}" \
			--ignore-path ".prettierignore" || true
	elif [ -f "$Root/node_modules/prettier/bin/prettier.cjs" ]; then
		node "$Root/node_modules/prettier/bin/prettier.cjs" \
			--write \
			"**/*.{ts,tsx,mts,cts,js,mjs,cjs,jsx,json,jsonc,md,mdx,astro,svelte,toml,yml,yaml,css,scss,html}" \
			--ignore-path ".prettierignore" || true
	else
		\echo "Prettier not found in node_modules - skipping."
		\echo "Run: pnpm install"
	fi

	\echo ""
	\echo "Glob formatting complete."
	\echo ""
}

#===============================================================================
# Main Command Router
#===============================================================================

case "${1:-}" in
dos2unix)
	FormatLineEndings
	;;
shell)
	FormatShell
	;;
prettier)
	FormatPrettier
	;;
rust)
	FormatRust
	;;
markdown)
	FormatMarkdown
	;;
python)
	FormatPython
	;;
glob)
	FormatGlob
	;;
"")
	FormatLineEndings
	FormatShell
	FormatMarkdown
	FormatPrettier
	FormatPython
	FormatRust
	;;
--help | -h)
	\echo "Usage: $0 [dos2unix|shell|prettier|glob|python|rust|markdown]"
	\echo ""
	\echo "  dos2unix  Normalize line endings (CRLF -> LF) with dos2unix"
	\echo "  shell     Format shell scripts with shfmt"
	\echo "  prettier  Format TS/JS/JSON/MD with Prettier + TypeScript.py"
	\echo "  glob      Format every file matching the editor glob with Prettier"
	\echo "  python    Format Python with ruff (pyproject.toml, 80 columns)"
	\echo "  rust      Format Rust with rustfmt (nightly) + Rust.py"
	\echo "  markdown  Format Markdown HTML tables with Markdown.py"
	\echo "  (no arg)  Run all seven in order"
	;;
*)
	\echo "Unknown target: $1"
	\echo "Use --help for usage information"
	\exit 1
	;;
esac
